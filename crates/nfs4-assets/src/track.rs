//! High-level track loading: `TR0.QFS` (textures) + `TR.FRD` (geometry).
//!
//! Produces a render-ready mesh grouped by track texture index. NFS4 stores no
//! texture coordinates; the original engine projects them procedurally, so we
//! do the same (dominant-axis planar projection, `UV_WORLD_SCALE` world units
//! per texture repeat).

use std::collections::BTreeMap;

use nfs4_vfs::{decompress_qfs, is_qfs, GameData};

use crate::frd::{self, Polygon, VRoad};
use crate::fsh::{self, FshArchive};
use crate::ini::Ini;
use crate::AssetError;

/// World units per texture repeat for the procedural UVs.
pub const UV_WORLD_SCALE: f32 = 2.5;

/// One VRoad sample: ref point, right, forward, left wall, right wall.
pub type RoadSample = ([f32; 3], [f32; 3], [f32; 3], f32, f32);

/// Round 659: use the original FRD raw-147 (content FSH151 ZR01) road mesh on
/// the HILLS pairfinal track instead of the rebuilt procedural ribbon.
/// Mirrors `retail_road::is_hills_pairfinal_vroad` on the engine's RoadSample
/// tuple (`(ref_pt, right, forward, left_wall, right_wall)`).
/// Rollback: `NFS4_ROAD_FRD_GEOM=0` (or `false`).
fn hills_frd_road_geom(road: &[RoadSample]) -> bool {
    if std::env::var("NFS4_ROAD_FRD_GEOM")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
    {
        return false;
    }
    is_hills_pairfinal_roads(road)
}

/// The byte-verified HILLS VRoad array check, on `RoadSample` tuples.
fn is_hills_pairfinal_roads(road: &[RoadSample]) -> bool {
    road.len() == 1087
        && (road[0].0[0] + 0.90188599).abs() < 1e-3
        && (road[0].0[2] - 1.9045563).abs() < 1e-3
}

/// Camera-facing billboard quad info (foliage/props).
#[derive(Debug, Clone, Copy)]
pub struct BillboardVertex {
    pub center: [f32; 3],
    pub half_w: f32,
    pub half_h: f32,
    pub corner: u8,
    /// Extra Y-axis rotation added to the camera-facing right vector. Zero is
    /// the old camera-facing billboard; retail TRF cards keep the baked yaw of
    /// their local quad (observed 9.91° / 10.66° in the journal).
    pub yaw: f32,
    /// Round 660: raw XObjChunk-2 kind-2 billboard (`sub_436A20` type 2) data.
    /// Retail rotates the object's *raw local vertex* with the per-object Y
    /// matrix from `sub_547250`/`sub_546CB0` and translates it by the
    /// object position (`sub_53A0A0`); it never builds the `half_w`/`half_h`
    /// card below. `None` for the foliage/generic billboards.
    pub retail_local: Option<[f32; 3]>,
    pub retail_origin: Option<[f32; 3]>,
}

#[derive(Debug, Clone, Copy)]
pub struct TrackVertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub color: u32,
    pub decal: bool,
    /// Distant backdrop geometry (the HZ horizon sheets): drawn without scene
    /// lighting so it blends into the sky the way the references show.
    pub unlit: bool,
    /// Round 660: include this vertex in `smooth_terrain_normals`' per-position
    /// normal/colour averaging.  True for terrain; STRF's degenerate quads get
    /// `face_normal`'s [0,1,0] fallback and would otherwise be averaged with
    /// their coincident neighbours, while the retail vertex stream keeps the
    /// baked shading (126/126 STRF journal vertices equal the raw shading).
    pub smooth_shading: bool,
    pub billboard: Option<BillboardVertex>,
    /// Round 662: retail kind-4 object quad (`sub_436A20` kind4 state -1 ->
    /// `sub_53A0A0`).  The original does NOT build `local + position` in world
    /// space; it converts the object origin to camera space first and converts
    /// the raw local FRD vertex with the same matrix rows, then adds the two
    /// f32 results.  Only kind-4 objects with <= 20 vertices take that branch.
    /// `Some` only for those vertices; everything else keeps the
    /// `sub_454100` world path.
    pub retail_object_local: Option<[f32; 3]>,
    pub retail_object_origin: Option<[f32; 3]>,
}

/// Round 703: retail `sub_434690` static-polygon texture animation.
///
/// `animflags != 0 && texflags & 0x20 == 0` replaces the material pointer
/// with `unk_64F9D0 + 12 * (raw + frame)` where
///
/// ```text
/// frame = (dword_853B5C / (animflags >> 3)) % (animflags & 7)
/// ```
///
/// (`dword_853B5C` = the 64 Hz simulation tick, engine `sim_clock.ticks()`).
/// The old Round 309 hardcode `raw 59 + animflags 43 -> content 61 (FLG3)`
/// came from the pairfinal journal and treated one animation frame as static;
/// the tick-451 oracle (`same_tick_hud_v4`, RDC image 1036) actually samples
/// `raw 59 + frame 0 -> FLG1 (content 59)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextureAnim {
    /// Raw FRD texture field (`v22[4]`): frame `n` is material `raw + n`.
    pub raw: u32,
    /// `animflags >> 3` (retail tick divisor).
    pub step: u32,
    /// `animflags & 7` (retail frame count).
    pub count: u32,
}

impl TextureAnim {
    /// Frame index for a 64 Hz simulation tick (`dword_853B5C`).
    pub fn frame(self, tick: u64) -> u32 {
        let step = self.step.max(1) as u64;
        let count = self.count.max(1) as u64;
        ((tick / step) % count) as u32
    }

    /// FSH content index of the frame drawn at `tick` (frames are consecutive
    /// material-table entries, then run through the four-FSH-skip remap).
    pub fn content_at(self, tick: u64) -> u32 {
        frd::frd_texture_to_content_index(self.raw + self.frame(tick))
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrackBatch {
    pub texture: u32,
    pub indices: Vec<u32>,
    /// Foliage/prop batch: alpha-test cutout.
    pub alpha_test: bool,
    /// World-space centre of the geometry in this batch (for distance culling).
    pub center: [f32; 3],
    /// 0 = always, 1 = low-detail LOD (chunk 2), 2 = high-detail (chunk 4).
    pub lod: u8,
    /// Road-marking decal (ZR02..ZR40): render with a depth bias so it wins
    /// against the asphalt polygon it shares.
    pub decal: bool,
    /// Chunk-6 ground-detail overlay (alpha-blended HZ colour patch).
    pub overlay: bool,
    /// Retail XObjChunk-2 static billboard card (TRF1/TRF2). Must survive the
    /// near-distance TRB/TRF backdrop filter in the engine.
    pub object_billboard: bool,
    /// Round564: source FRD block index for procedural object billboard batches.
    /// None for ordinary static/global/procedural batches without block provenance.
    pub object_block_idx: Option<u16>,
    /// Round 700: raw FRD block that owns this batch's ordinary static polygons.
    /// `None` for objects/global/procedural batches.  The engine uses it to
    /// reproduce retail's road-block draw order (block[current_sector].nbdData).
    pub block: Option<u16>,
    /// Round 703: retail tick-driven texture animation (only the HILLS
    /// `animflags == 43` flag polygons currently hit this).
    pub anim: Option<TextureAnim>,
}

#[derive(Debug, Clone, Default)]
pub struct TrackMesh {
    pub vertices: Vec<TrackVertex>,
    pub batches: Vec<TrackBatch>,
    /// Round 318: raw FRD `block.shading[vi]` colours keyed by the block
    /// vertex world position.  `mesh.vertices[].color` is after
    /// smooth_terrain_normals (and skipped lane/raw147 polygons never reach
    /// `mesh.vertices`), so procedural road/marking vertices use this table
    /// to recover their retail shading colour by position.
    pub frd_shading: Vec<([f32; 3], u32)>,
    /// Round543 debug provenance for FRD global kind-1 horizon polygons.
    /// Each entry owns four emitted TrackMesh vertex slots at `vertex_base`;
    /// `triangles` are the effective retail-oriented child triangles (two for
    /// unique quads, one for repeated-vertex unique triangles) used by the
    /// debug-only runtime front-face filter.
    pub global_horizon_polys: Vec<GlobalHorizonPolyDebug>,
    /// Round550 diagnostic provenance for raw static FRD quads.
    pub static_frd_quads: Vec<StaticFrdQuadDebug>,
    /// Round 655: per-vertex `(block_idx, chunk)` of ordinary FRD block
    /// polygons emitted from `block.polygons`.  `block_idx == u16::MAX` means
    /// "no block provenance" (objects, global props, procedural road, ...).
    ///
    /// `sub_437770` visits only the current sector's `nbdData` candidate
    /// blocks and calls `sub_434690(block, chunk, ...)` for the block's chunk
    /// call set (`v50`, `v50+1`, 7, 8, 9, 10 and 6 when `v50==4`).  That block
    /// gate + chunk set therefore applies to every polygon of a block, not
    /// only the unique-vertex quads tracked by `static_frd_quads`
    /// (non-quad triangles and quads with a repeated corner index were
    /// leaking through the quad-only filter: Round 655).
    ///
    /// Round 737: for object vertices (`block_idx == u16::MAX`, tagged by
    /// `tag_object_provenance`) the chunk byte carries the retail depth-list
    /// layer instead: `7 + object_chunk` for `block.objects` chunks 0..3 and
    /// 9 for the two global object arrays (`sub_437770`'s `sub_436A20`
    /// calls append them to the same layer-7..10 lists as static chunk 7..10).
    pub static_poly_sources: Vec<(u16, u8)>,
}

#[derive(Debug, Clone)]
pub struct GlobalHorizonPolyDebug {
    pub object_idx: u16,
    pub polygon_idx: u16,
    pub vertex_base: u32,
    pub triangles: Vec<[u32; 3]>,
}

/// Round 669: one raw FRD chunk-6 static lane-marking polygon.
///
/// `sub_434690(layer=6)` reads the block's chunk-6 polygons and emits them as
/// 64-byte descriptors.  Their texture field is a raw 16-bit FSH field:
/// 2048 resolves to the lin0 record (state1 handle 0x1002 = 4098, the slot-1
/// edge strips) and 2054 to lin6 (0x1008 = 4104, the slot-7 centre strip).
/// The four corners below are kept in raw FRD `poly.v` order; retail's
/// descriptor order is (n1, n0, n3, n2).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FrdMarkingPolygon {
    /// Raw FRD block index (the leaf of the 437770 sector gate).
    pub block: u16,
    /// Index of this polygon in `block.polygons` (all chunks concatenated).
    pub polygon: u16,
    /// Raw 16-bit FRD texture field: 2048 (edge) or 2054 (centre).
    pub texture: u16,
    pub texflags: u16,
    pub animflags: u8,
    /// Raw FRD block vertex indices in polygon order n0..n3.
    pub v: [u16; 4],
    /// World-space corners in raw order n0..n3 (exact FRD f32 values).
    pub vertices: [[f32; 3]; 4],
    /// `block.shading[vi]` colours in raw order n0..n3.
    pub shading: [u32; 4],
}

/// Debug-only provenance for one raw static FRD quad (four emitted TrackMesh
/// slots starting at `vertex_base`).
///
/// `object_origin` is the *only* field the runtime exact/approx quad selector
/// reads: it skips object-origin quads unless `NFS4_FRD_OBJECT4_EXACT=1`.
/// Every other field below (including the Round590 `object_*` / texture
/// fields) is metadata for the `NFS4_FRD_QUAD_PROVENANCE_FILE` / JSONL
/// sidecars and never takes part in emission or culling decisions.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct StaticFrdQuadDebug {
    /// Raw FRD block index for ordinary block polygons and `block.objects`
    /// quads. For global object quads this is the global object index, as
    /// before Round590 (`object_idx` is the authoritative value there).
    pub block_idx: u16,
    pub polygon_idx: u16,
    pub chunk: u8,
    pub texflags: u16,
    pub animflags: u8,
    pub vertex_base: u32,
    /// True for kind-4 quads emitted from `block.objects`/`global_objects`.
    pub object_origin: bool,
    /// Round590: owning `obj_idx` inside `block.objects`, or inside
    /// `track.global_objects` when `object_global` is true. `None` for
    /// ordinary block polygons.
    pub object_idx: Option<u32>,
    /// `obj.position` (object placement offset); `[0.0; 3]` for ordinary
    /// quads.
    pub object_position: [f32; 3],
    /// Raw FRD `obj.kind`; 0 for ordinary quads.
    pub object_kind: u32,
    /// Raw FRD `obj.object_chunk` (0..=4, or `u8::MAX` for the two global
    /// object arrays); `None` for ordinary quads.
    pub object_chunk: Option<u8>,
    /// True when `object_idx` indexes `track.global_objects`, false when it
    /// indexes `block.objects` (and false for ordinary quads).
    pub object_global: bool,
    /// Raw FRD object record index (`obj.index`); 0 for ordinary quads.
    pub object_record_index: u32,
    /// `obj.vertices.len()` at load time; 0 for ordinary quads.
    pub object_vertex_count: u32,
    /// `obj.polygons.len()` at load time; 0 for ordinary quads.
    pub object_polygon_count: u32,
    /// Raw 11-bit FSH texture index (`poly.texture_index()`), for ordinary
    /// and object quads alike.
    pub raw_texture_index: u32,
    /// Raw `poly.texture` u16 field (includes the lane bit 0x0800), for
    /// ordinary and object quads alike.
    pub poly_texture_raw: u16,
}

impl StaticFrdQuadDebug {
    /// Provenance for a quad emitted directly from `block.polygons`.
    fn ordinary(block_idx: u16, polygon_idx: u16, poly: &Polygon, vertex_base: u32) -> Self {
        Self {
            block_idx,
            polygon_idx,
            chunk: poly.chunk,
            texflags: poly.texflags,
            animflags: poly.animflags,
            vertex_base,
            object_origin: false,
            object_idx: None,
            object_position: [0.0; 3],
            object_kind: 0,
            object_chunk: None,
            object_global: false,
            object_record_index: 0,
            object_vertex_count: 0,
            object_polygon_count: 0,
            raw_texture_index: poly.texture_index(),
            poly_texture_raw: poly.texture,
        }
    }

    /// Round 669: provenance for an FRD chunk-6 lane-marking quad
    /// (`retail_markings::build_frd_lines`).  The engine appends these to
    /// `static_frd_quads` so the ordinary sub_434690 exact selector
    /// (block/chunk gate, 1/w <= 500, vertex-20 flags, winding) applies to
    /// the original marking geometry as well.
    pub fn marking(poly: &FrdMarkingPolygon, vertex_base: u32) -> Self {
        Self {
            block_idx: poly.block,
            polygon_idx: poly.polygon,
            chunk: 6,
            texflags: poly.texflags,
            animflags: poly.animflags,
            vertex_base,
            object_origin: false,
            object_idx: None,
            object_position: [0.0; 3],
            object_kind: 0,
            object_chunk: None,
            object_global: false,
            object_record_index: 0,
            object_vertex_count: 0,
            object_polygon_count: 0,
            raw_texture_index: (poly.texture & 0x07FF) as u32,
            poly_texture_raw: poly.texture,
        }
    }

    /// Provenance for a kind-4 quad emitted from `block.objects`
    /// (`object_global == false`, `block_idx` = raw block index) or
    /// `track.global_objects` (`object_global == true`, `block_idx` = global
    /// object index, matching the pre-Round590 meaning of that column).
    fn object(
        block_idx: u16,
        object_idx: u32,
        object_global: bool,
        obj: &frd::Object,
        polygon_idx: u16,
        poly: &Polygon,
        vertex_base: u32,
    ) -> Self {
        Self {
            block_idx,
            polygon_idx,
            chunk: poly.chunk,
            texflags: poly.texflags,
            animflags: poly.animflags,
            vertex_base,
            object_origin: true,
            object_idx: Some(object_idx),
            object_position: obj.position,
            object_kind: obj.kind,
            object_chunk: Some(obj.object_chunk),
            object_global,
            object_record_index: obj.index,
            object_vertex_count: obj.vertices.len() as u32,
            object_polygon_count: obj.polygons.len() as u32,
            raw_texture_index: poly.texture_index(),
            poly_texture_raw: poly.texture,
        }
    }
}

impl TrackMesh {
    pub fn triangle_count(&self) -> usize {
        self.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}

/// Environment description imported from `TR.INI`/`TRN.INI` and cached as YAML.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct TrackEnv {
    pub sky_top: [u8; 3],
    pub sky_bottom: [u8; 3],
    pub fog_color: [u8; 3],
    /// 0..100 as stored in the file.
    pub fog_density: f32,
    /// `[fog] fogHorizon` (0..1) and `[STRIP12] hrzfRadius`: the retail fog
    /// distance is `(1 - fog_horizon) * hrzf_radius * 0.01` and the density
    /// divisor is `that * 5 * (100 - fog_density)`, i.e. a coefficient of
    /// `1 / divisor` (see sub_4CD4A0 / sub_4BFBB0 in re/decompiled).
    pub fog_horizon: f32,
    pub hrzf_radius: f32,

    pub horizon_offset: f32,
    pub sun_color: [u8; 3],
    /// `[light] AmbientRed/Green/Blue` (0..255 each).
    pub ambient: [u8; 3],
    /// `[light] lightTheta` / `lightRho`: spherical sun direction.
    /// `[sun] angleTheta/angleRho`: where the sun glow sprite is placed. The
    /// directional light is separate (`light_theta/light_rho`).
    pub sun_theta: f32,
    pub sun_rho: f32,
    pub light_theta: f32,
    pub light_rho: f32,
    /// `[light] carshadow`: RGBA bytes used for the contact shadow.
    pub car_shadow: [u8; 4],
    /// `[strip] hrzAngle`, radians.
    pub sun_angle: f32,
    /// `[clouds] cloudBright`, 0..255.
    pub cloud_bright: u8,
    pub wind_speed: f32,
    /// `[fog region N]` sections: slice-ranged haze with its own start/centre/end
    /// colour and density (TR.INI, loaded by `sub_4C70A0`).
    pub fog_regions: Vec<FogRegion>,
}

/// One `[fog region N]` block from TR.INI.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FogRegion {
    pub start_slice: f32,
    pub start_color: [u8; 3],
    pub start_density: f32,
    pub center_slice: f32,
    pub center_color: [u8; 3],
    pub center_density: f32,
    pub end_slice: f32,
    pub end_color: [u8; 3],
    pub end_density: f32,
}

impl Default for TrackEnv {
    fn default() -> Self {
        Self {
            sky_top: [64, 30, 130],
            sky_bottom: [30, 30, 60],
            fog_color: [30, 30, 60],
            fog_density: 50.0,
            fog_horizon: 0.75,
            hrzf_radius: 1200.0,
            horizon_offset: 0.0,
            sun_color: [238, 182, 81],
            ambient: [100, 100, 100],
            sun_theta: 0.50,
            sun_rho: 0.22,
            light_theta: 0.77,
            light_rho: 0.15,
            car_shadow: [111, 255, 255, 255],
            sun_angle: 0.0,
            cloud_bright: 200,
            wind_speed: 10.0,
            fog_regions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TrackAssets {
    pub fsh: FshArchive,
    pub mesh: TrackMesh,
    pub vroad: Vec<VRoad>,
    pub blocks: usize,
    pub objects: usize,
    pub env: TrackEnv,
    /// `SKY.QFS` cloud/haze sprites (ARGB8888), when the track ships one.
    pub sky: Option<FshArchive>,
    /// Polygon count per chunk index (11 groups).
    pub chunk_counts: [(u8, usize); 11],
    /// FSH texture names, indexed like `Polygon::texture_index`.
    pub texture_names: Vec<String>,
    /// Round 654: per-block static sector-rule inputs (centre, 4 ptBounding
    /// corners at block header +132, parsed nbdData table).  The engine keeps
    /// these for the runtime `sub_435280`/`437770` rule; they are the same
    /// `Track.blocks` the FRD parser produced.
    pub block_sector: Vec<BlockSectorInfo>,
    /// Round 669: raw HILLS TR.FRD chunk-6 lane-marking polygons (texture
    /// 2048/2054).  Retail's sub_434690 reads these vertices directly instead
    /// of generating them from VRoad; `retail_markings::build_frd_lines`
    /// turns them into the slot-1/slot-7 marking layers.
    pub marking_polys: Vec<FrdMarkingPolygon>,
}

/// Minimal block header data needed by the static-sector visibility rule.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockSectorInfo {
    /// Block header +120 (`centre`, only x/z are read by `437770`).
    pub centre: [f32; 3],
    /// Block header +132: four bbox corners (`ptBounding`).
    pub pt_bounding: [[f32; 3]; 4],
    /// Valid `nbdData` entries in table order.
    pub neighbours: Vec<frd::BlockNeighbour>,
}

/// Load track `name` (e.g. `UK`) from `DATA/TRACKS/<name>/`.
pub fn load(game: &GameData, name: &str) -> Result<TrackAssets, AssetError> {
    let dir = format!("DATA/TRACKS/{name}");
    let qfs_raw = game.read(&format!("{dir}/TR0.QFS"))?;
    let fsh_bytes = if is_qfs(&qfs_raw) {
        decompress_qfs(&qfs_raw)?
    } else {
        qfs_raw
    };
    let fsh = fsh::parse(&fsh_bytes)?;
    log::info!(
        "track {name}: {} textures ({} decoded)",
        fsh.len(),
        fsh.decoded_count()
    );
    if std::env::var("NFS4_DUMP_TEX_NAMES").is_ok() {
        let mut names: Vec<&str> = fsh.names.iter().map(String::as_str).collect();
        names.sort_unstable();
        log::info!("track {name} texture names: {}", names.join(" "));
    }

    let env = load_env(game, &dir, name);
    log::info!(
        "track {name}: sky {:?}..{:?}, fog {:?} density {}",
        env.sky_top,
        env.sky_bottom,
        env.fog_color,
        env.fog_density
    );

    let sky = game.read(&format!("{dir}/SKY.QFS")).ok().and_then(|raw| {
        let bytes = if is_qfs(&raw) {
            decompress_qfs(&raw).ok()?
        } else {
            raw
        };
        match fsh::parse(&bytes) {
            Ok(f) => {
                log::info!("track {name}: sky archive has {} textures", f.len());
                Some(f)
            }
            Err(e) => {
                log::warn!("track {name}: SKY.QFS parse failed: {e}");
                None
            }
        }
    });

    // Retail ships TR.FRD (day) and TRN.FRD (night); allow an override for
    // comparing the two geometry sets.
    let frd_name = std::env::var("NFS4_TRACK_FRD").unwrap_or_else(|_| "TR.FRD".into());
    let frd_bytes = game.read(&format!("{dir}/{frd_name}"))?;
    let track = frd::parse(&frd_bytes)?;
    log::info!(
        "track {name}: {} blocks, {} vroad samples, {} global objects",
        track.blocks.len(),
        track.vroad.len(),
        track.global_objects.len()
    );

    let texture_names: Vec<String> = fsh
        .images
        .iter()
        .map(|i| i.as_ref().map(|im| im.name.clone()).unwrap_or_default())
        .collect();
    // Round 702: retail's per-texture classification for the alpha-cutout
    // ("props") phase is NOT the texture name.  `sub_532920` sets the
    // material flags byte (`unk_64F9D0 + 12*i + 8`) bit 4 when the decoded
    // texture has at least one transparent texel; `sub_523520` then puts
    // exactly those records into the sub_523520 depth buckets.  The pairfinal
    // dump's material table agrees with this predicate for 148/152 HILLS
    // textures (the four 1x1 HZ lane swatches are the only mismatch and the
    // engine never renders lane polygons).  Compute the same predicate from
    // the decoded RGBA (alpha==0 palette entries).
    let texture_cutout: Vec<bool> = fsh
        .images
        .iter()
        .map(|i| {
            i.as_ref()
                .map(|im| im.rgba.chunks_exact(4).any(|p| p[3] == 0))
                .unwrap_or(false)
        })
        .collect();
    let mut arc = Vec::with_capacity(track.vroad.len());
    let mut total = 0.0f32;
    for (i, v) in track.vroad.iter().enumerate() {
        if i > 0 {
            let p = track.vroad[i - 1].ref_pt;
            total += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        arc.push(total);
    }
    let mut arc = Vec::with_capacity(track.vroad.len());
    let mut total = 0.0f32;
    for (i, v) in track.vroad.iter().enumerate() {
        if i > 0 {
            let p = track.vroad[i - 1].ref_pt;
            total += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        arc.push(total);
    }
    let road: Vec<RoadSample> = track
        .vroad
        .iter()
        .map(|v| {
            (
                v.ref_pt,
                v.right,
                v.forward,
                v.left_wall.max(1.0),
                v.right_wall.max(1.0),
            )
        })
        .collect();
    let mut mesh = TrackMesh::default();
    let mut batches: Vec<TrackBatch> = Vec::new();
    let mut objects = 0usize;
    let mut chunk_counts = [0usize; 11];

    // Default: skip chunk 0 (coarse base LOD, whose TRB quads span/overlap the
    // finer chunk-4 quads; the journal has zero chunk-0-only draws and skipping
    // it removes the remaining TRB order mismatches - Round-310 report), chunk
    // 2 (overlapping mid-distance layer) and chunk 6 (horizon strip, handled by
    // the sky). NFS4_TRACK_CHUNKS overrides this.
    let chunk_filter: Option<Vec<u8>> = std::env::var("NFS4_TRACK_CHUNKS")
        .ok()
        .map(|v| v.split(',').filter_map(|p| p.trim().parse().ok()).collect())
        .or_else(|| {
            Some(
                (0u8..11)
                    .filter(|c| *c != 0 && *c != 2 && *c != 6)
                    .collect(),
            )
        });
    // Round 590 debug-only: kind4 block.objects are also skipped when their
    // source block is outside the captured retail sector-visible set.  This
    // mirrors the existing static-quad and object-billboard sector filters;
    // unset env leaves the historical emission untouched.
    let sector_allowed_debug = sector_visible_allowed_debug();
    for (block_idx, block) in track.blocks.iter().enumerate() {
        let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut anims: BTreeMap<u32, TextureAnim> = BTreeMap::new();
        for (poly_idx, poly) in block.polygons.iter().enumerate() {
            chunk_counts[poly.chunk as usize] += 1;
            if let Some(filter) = &chunk_filter {
                if !filter.contains(&poly.chunk) {
                    continue;
                }
            }
            let old_vertices = mesh.vertices.len();
            // Round 655: keep the per-vertex block/chunk provenance aligned
            // with `mesh.vertices` before this polygon (any vertices added by
            // non-block geometry since the previous polygon keep the invalid
            // marker via the gap fill below).
            if mesh.static_poly_sources.len() < old_vertices {
                mesh.static_poly_sources.resize(old_vertices, (u16::MAX, 0));
            }
            emit_polygon(
                &mut mesh,
                &mut buckets,
                &mut anims,
                poly,
                poly.chunk,
                &block.vertices,
                &block.shading,
                [0.0; 3],
                None,
                &texture_names,
                &road,
                &arc,
            );
            mesh.static_poly_sources.extend(std::iter::repeat_n(
                (block_idx as u16, poly.chunk),
                mesh.vertices.len() - old_vertices,
            ));
            let unique4 = poly
                .v
                .iter()
                .enumerate()
                .all(|(i, v)| !poly.v[..i].contains(v));
            if unique4 && mesh.vertices.len() == old_vertices + 4 {
                mesh.static_frd_quads.push(StaticFrdQuadDebug::ordinary(
                    block_idx as u16,
                    poly_idx as u16,
                    poly,
                    old_vertices as u32,
                ));
            }
        }
        // Round 700: block.objects polygons are drawn by retail in a later
        // object pass, not merged with the block's road-surface textures.
        let mut obj_buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut obj_anims: BTreeMap<u32, TextureAnim> = BTreeMap::new();
        for (obj_idx, obj) in block.objects.iter().enumerate() {
            if std::env::var("NFS4_OBJ_KINDS").is_ok() && obj.kind == 1 {
                let tex: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get((p.texture / 8) as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                log::info!(
                    "KIND1 pos {:?} polys {} tex {:?}",
                    obj.position,
                    obj.polygons.len(),
                    &tex[..tex.len().min(6)]
                );
            }
            // Round 308: retail draws the chunk-2 static XObj cards (HILLS
            // TRF1/TRF2 trees) as Y-axis billboards. The journal contains 17
            // such draws, each matching one `block.objects[2]` 4v/1p object
            // bit-for-bit after the rotation in `Billboard::position`.
            // See build/recon/agent_round308/backdrop_report.md.
            let obj_batches_before = batches.len();
            let obj_vertices_before = mesh.vertices.len();
            let obj_layer = 7 + obj.object_chunk as u8;
            if emit_trf_object_billboard(&mut mesh, &mut batches, obj, &texture_names) {
                for b in batches.iter_mut().skip(obj_batches_before) {
                    b.object_block_idx = Some(block_idx as u16);
                }
                tag_object_provenance(&mut mesh, obj_vertices_before, obj_layer);
                objects += 1;
                continue;
            }
            if emit_lmp_object_billboard(&mut mesh, &mut batches, obj, &texture_names) {
                for b in batches.iter_mut().skip(obj_batches_before) {
                    b.object_block_idx = Some(block_idx as u16);
                }
                tag_object_provenance(&mut mesh, obj_vertices_before, obj_layer);
                objects += 1;
                continue;
            }
            // Static props only for now; animated/special carry extra prefixes
            // and are still parsed so the block walk stays in sync.
            if obj.kind == 2 || obj.kind == 3 || obj.kind == 4 || obj.kind == 6 {
                objects += 1;
                if std::env::var("NFS4_OBJ_TEX").is_ok() {
                    let mut set: Vec<&str> = obj
                        .polygons
                        .iter()
                        .map(|p| {
                            texture_names
                                .get((p.texture / 8) as usize)
                                .map(String::as_str)
                                .unwrap_or("?")
                        })
                        .collect();
                    set.sort_unstable();
                    set.dedup();
                    log::info!(
                        "obj kind {} pos {:?} polys {} tex {:?}",
                        obj.kind,
                        obj.position,
                        obj.polygons.len(),
                        set
                    );
                }
                for (poly_idx, poly) in obj.polygons.iter().enumerate() {
                    if obj.kind == 4 && skip_object4_raw_texture(poly) {
                        continue;
                    }
                    if obj.kind == 4
                        && sector_allowed_debug
                            .as_ref()
                            .map(|a| !a.contains(&(block_idx as u16)))
                            .unwrap_or(false)
                    {
                        continue;
                    }
                    let old_vertices = mesh.vertices.len();
                    // Round 662: `sub_436A20` kind4 state -1 calls
                    // `sub_53A0A0` for objects with <= 20 vertices; that
                    // function keeps the object origin separate (object
                    // position minus view position, transformed to camera
                    // space) instead of rounding `local + position` to a
                    // world-space f32.
                    let kind4_origin = if obj.kind == 4 && obj.vertices.len() <= 20 {
                        Some(obj.position)
                    } else {
                        None
                    };
                    emit_polygon(
                        &mut mesh,
                        &mut obj_buckets,
                        &mut obj_anims,
                        poly,
                        8 + obj.kind as u8,
                        &obj.vertices,
                        &obj.shading,
                        obj.position,
                        kind4_origin,
                        &texture_names,
                        &road,
                        &arc,
                    );
                    tag_object_provenance(&mut mesh, old_vertices, obj_layer);
                    if obj.kind == 4
                        && mesh.vertices.len() == old_vertices + 4
                        && poly
                            .v
                            .iter()
                            .enumerate()
                            .all(|(i, v)| !poly.v[..i].contains(v))
                    {
                        // Round590 debug-only provenance: object_idx is the
                        // position inside this block's `objects` array.
                        mesh.static_frd_quads.push(StaticFrdQuadDebug::object(
                            block_idx as u16,
                            obj_idx as u32,
                            false,
                            obj,
                            poly_idx as u16,
                            poly,
                            old_vertices as u32,
                        ));
                    }
                }
            }
        }
        let mut center = [0.0f32; 3];
        if !block.vertices.is_empty() {
            for v in &block.vertices {
                center[0] += v[0];
                center[1] += v[1];
                center[2] += v[2];
            }
            let n = block.vertices.len() as f32;
            center = [center[0] / n, center[1] / n, center[2] / n];
        }
        flush_batches(
            &mut batches,
            obj_buckets,
            &obj_anims,
            &texture_names,
            &texture_cutout,
            center,
            None,
        );
        flush_batches(
            &mut batches,
            buckets,
            &anims,
            &texture_names,
            &texture_cutout,
            center,
            Some(block_idx as u16),
        );
    }
    {
        let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        // Global props: flush per object so each batch carries its own centre.
        // A single merged batch would average to the origin and then be culled
        // as "far away", which is why roadside trees/bushes never appeared.
        // Round542 debug-only visibility for the R311 journal-proven horizon
        // kind-1 objects.  Unset keeps the historical unconditional emission
        // of every kind-1 object/polygon.
        //   "1"/"true"/"all": full R311 journal-visible subset:
        //      obj0 (raw65 GRB1, texflags0): polys 0..=12,16..=18 (13..=15
        //          are the three quads absent from journal draws 1516..1531)
        //      obj5 (raw67 GRD1, texflags0): polys 0..=4 (poly5 absent from
        //          journal draws 1532..1536)
        //      all other kind-1 objects: no journal draw (off-screen/behind or
        //          texflags16 no vertex-set match) -> skip.
        //   "grb1_obj0": only apply the R311-proven obj0 polygon mask;
        //      every other global object remains as before.
        let journal_visible =
            std::env::var("NFS4_GLOBAL_OBJECTS_JOURNAL_VISIBLE").unwrap_or_default();
        for (obj_idx, obj) in track.global_objects.iter().enumerate() {
            if std::env::var("NFS4_OBJ_KINDS").is_ok() && obj.kind == 1 {
                let tex: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get((p.texture / 8) as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                let real: Vec<&str> = obj
                    .polygons
                    .iter()
                    .map(|p| {
                        texture_names
                            .get(p.texture_index() as usize)
                            .map(String::as_str)
                            .unwrap_or("?")
                    })
                    .collect();
                log::info!(
                    "KIND1 pos {:?} polys {} tex/8 {:?} real {:?} lane {}",
                    obj.position,
                    obj.polygons.len(),
                    &tex[..tex.len().min(4)],
                    &real[..real.len().min(4)],
                    obj.polygons.first().map(|p| p.is_lane()).unwrap_or(false)
                );
            }
            // Round 311: global XObj kind-1 objects are the distant horizon
            // meshes. HILLS global chunk 0 holds eight of them (132 polygons,
            // 264 triangles); the pairfinal journal draws the visible subset:
            //   * object 0: 26 verts / 19 polys, raw texture 65 -> FSH65 GRB1,
            //     texflags 0, animflags 0. Journal draws 1516..1531 = its
            //     polygons 0..12 and 16..18 (screen x1214..2083, y708..1038,
            //     z 0.99808..0.99893). Back-projecting with state.json's camera
            //     lands on object 0's world vertices to 0.07 m; the engine
            //     camera's vertices agree to 0.043 px.
            //   * object 5: 12 verts / 6 polys, raw 67 -> FSH67 GRD1,
            //     journal draws 1532..1536 = its polygons 0..4.
            // The other six objects project off-screen/behind the camera or
            // (objects 3/4/6, all texflags 16) are not in the journal draw list.
            // Skipping kind 1 removed these layers from the engine entirely:
            // the 240x136 dense audit had 83 GRB1 journal_only points and 49
            // exact-top points still missing a GRB1 layer. There is no state
            // or texture difference: the journal draws them with the same
            // state table as ordinary scene geometry (key106 z-write=1, key1
            // texture handle), so the defect was this loader gate.
            // Emit global kind 1 unconditionally (NFS4_HORIZON_OBJ is obsolete;
            // an override is no longer needed).
            if obj.kind == 1 || obj.kind == 2 || obj.kind == 3 || obj.kind == 4 || obj.kind == 6 {
                objects += 1;
                let mut obj_buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
                let mut obj_anims: BTreeMap<u32, TextureAnim> = BTreeMap::new();
                for (poly_idx, poly) in obj.polygons.iter().enumerate() {
                    if obj.kind == 1 {
                        let skip = match journal_visible.as_str() {
                            "1" | "true" | "all" => match obj_idx {
                                0 => !(poly_idx <= 12 || (16..=18).contains(&poly_idx)),
                                5 => poly_idx > 4,
                                _ => true,
                            },
                            "grb1_obj0" => obj_idx == 0 && (13..=15).contains(&poly_idx),
                            _ => false,
                        };
                        if skip {
                            continue;
                        }
                    }
                    let old_vertices = mesh.vertices.len();
                    emit_polygon(
                        &mut mesh,
                        &mut obj_buckets,
                        &mut obj_anims,
                        poly,
                        8 + obj.kind as u8,
                        &obj.vertices,
                        &obj.shading,
                        obj.position,
                        if obj.kind == 4 && obj.vertices.len() <= 20 {
                            Some(obj.position)
                        } else {
                            None
                        },
                        &texture_names,
                        &road,
                        &arc,
                    );
                    // Round 737: the two global object arrays are appended to
                    // retail's layer-9 depth list by the final `sub_436A20`
                    // calls of `sub_437770` (`&v37`, a2 = 0).
                    tag_object_provenance(&mut mesh, old_vertices, 9);
                    // Round543 debug provenance: capture the effective
                    // retail-oriented child triangles of each emitted global
                    // kind-1 polygon.  Normal/quad emission adds exactly four
                    // vertex slots (p0..p3 in raw order); repeated-vertex
                    // polygons use their unique raw-order triangle instead.
                    if obj.kind == 4
                        && mesh.vertices.len() == old_vertices + 4
                        && poly
                            .v
                            .iter()
                            .enumerate()
                            .all(|(i, v)| !poly.v[..i].contains(v))
                    {
                        // Round590 debug-only provenance: object_idx and
                        // block_idx both hold the global object index here.
                        mesh.static_frd_quads.push(StaticFrdQuadDebug::object(
                            obj_idx as u16,
                            obj_idx as u32,
                            true,
                            obj,
                            poly_idx as u16,
                            poly,
                            old_vertices as u32,
                        ));
                    }
                    if obj.kind == 1 && mesh.vertices.len() == old_vertices + 4 {
                        let mut unique_slots: Vec<usize> = Vec::new();
                        for slot in 0..4usize {
                            if !poly.v[..slot].iter().any(|&v| v == poly.v[slot]) {
                                unique_slots.push(slot);
                            }
                        }
                        let base = old_vertices as u32;
                        let triangles = if unique_slots.len() == 4 {
                            vec![[base + 1, base, base + 3], [base + 1, base + 3, base + 2]]
                        } else if unique_slots.len() == 3 {
                            vec![[
                                base + unique_slots[0] as u32,
                                base + unique_slots[1] as u32,
                                base + unique_slots[2] as u32,
                            ]]
                        } else {
                            Vec::new()
                        };
                        if !triangles.is_empty() {
                            mesh.global_horizon_polys.push(GlobalHorizonPolyDebug {
                                object_idx: obj_idx as u16,
                                polygon_idx: poly_idx as u16,
                                vertex_base: base,
                                triangles,
                            });
                        }
                    }
                }
                flush_batches(
                    &mut batches,
                    obj_buckets,
                    &obj_anims,
                    &texture_names,
                    &texture_cutout,
                    obj.position,
                    None,
                );
            }
        }
        let _ = &mut buckets;
    }

    // Merge per-block batches into ~250 m cells so the draw count stays well
    // below the THRASH uniform ring (4096 draws/frame) while still allowing
    // distance culling per cell.
    {
        use std::collections::HashMap;
        let mut merged: HashMap<(u32, i32, i32, i32), TrackBatch> = HashMap::new();
        for b in batches {
            // Round 309: content-correct TRB/TRF polygons are no longer special
            // "skip" batches; merge them into the same 250 m cells as every
            // other static polygon (the old separate-per-block rule exposed
            // extra near-CPU geometry not submitted by the journal frame).
            let keep_separate = false;
            if keep_separate {
                merged.insert(
                    (
                        b.texture * 8 + b.lod as u32 * 2 + b.overlay as u32,
                        i32::MIN,
                        b.center[0] as i32,
                        b.center[2] as i32,
                    ),
                    b,
                );
                continue;
            }
            let cell = |v: f32| (v / 250.0).floor() as i32;
            // Keep object-billboard provenance exact: different source blocks
            // must never merge into one batch (same block/texture may merge).
            // Round 654: always keep this provenance (previously only with
            // NFS4_FRD_SECTOR_VISIBLE_SET) so the default sector rule can hide
            // a denied block's billboards without touching static-quad batches.
            // Round 700: retail keeps one draw per (block, texture) inside a
            // road block (437770 -> 434690 walks block.nbdData, then the
            // per-block texture buckets).  Do not merge different blocks of
            // the same texture into one 250 m cell batch.
            let key = if let Some(block) = b.block {
                (b.texture, i32::MIN + block as i32, 0, 0)
            } else if let Some(block) = b.object_block_idx {
                (
                    b.texture,
                    i32::MAX - block as i32,
                    cell(b.center[0]),
                    cell(b.center[2]),
                )
            } else {
                (
                    b.texture,
                    cell(b.center[0]),
                    cell(b.center[1]),
                    cell(b.center[2]),
                )
            };
            merged
                .entry(key)
                .and_modify(|m| m.indices.extend_from_slice(&b.indices))
                .or_insert(b);
        }
        batches = merged.into_values().collect();
        batches.sort_by_key(|b| (b.texture, b.center[0] as i32, b.center[2] as i32));
    }
    mesh.batches = batches;
    mesh.frd_shading = track
        .blocks
        .iter()
        .flat_map(|b| {
            b.vertices
                .iter()
                .zip(b.shading.iter())
                .map(|(v, &c)| (*v, c))
        })
        .collect();
    smooth_terrain_normals(&mut mesh);
    // Round 655: vertices added after the block loop (objects, global props,
    // procedural layers) have no static block provenance.
    if mesh.static_poly_sources.len() < mesh.vertices.len() {
        mesh.static_poly_sources
            .resize(mesh.vertices.len(), (u16::MAX, 0));
    }
    log::info!(
        "track {name}: {} vertices, {} triangles, {} texture batches, {objects} props",
        mesh.vertices.len(),
        mesh.triangle_count(),
        mesh.batches.len()
    );

    // Round 669: retain the raw FRD chunk-6 lane-marking polygons.  HILLS has
    // 2296 of them (texture 2048 x1544 = edge strips, 2054 x752 = centre);
    // every other chunk/object has no texture >= 2048.  They are HILLS-only
    // data in practice; nothing is synthesized here.  Skip degenerate quads
    // and out-of-range vertex indices (parser sanity).
    let marking_polys: Vec<FrdMarkingPolygon> = track
        .blocks
        .iter()
        .enumerate()
        .flat_map(|(bi, block)| {
            block
                .polygons
                .iter()
                .enumerate()
                .filter(move |(_, p)| {
                    p.chunk == 6
                        && (p.texture == 2048 || p.texture == 2054)
                        && !p.v.iter().enumerate().any(|(i, v)| p.v[..i].contains(v))
                        && p.v.iter().all(|&i| {
                            (i as usize) < block.vertices.len()
                                && (i as usize) < block.shading.len()
                        })
                })
                .map(move |(pi, p)| FrdMarkingPolygon {
                    block: bi as u16,
                    polygon: pi as u16,
                    texture: p.texture,
                    texflags: p.texflags,
                    animflags: p.animflags,
                    v: p.v,
                    vertices: std::array::from_fn(|k| block.vertices[p.v[k] as usize]),
                    shading: std::array::from_fn(|k| block.shading[p.v[k] as usize]),
                })
        })
        .collect();

    Ok(TrackAssets {
        fsh,
        mesh,
        block_sector: track
            .blocks
            .iter()
            .map(|b| BlockSectorInfo {
                centre: b.centre,
                pt_bounding: b.pt_bounding,
                neighbours: b.neighbours.clone(),
            })
            .collect(),
        vroad: track.vroad,
        blocks: track.blocks.len(),
        objects,
        env,
        sky,
        chunk_counts: std::array::from_fn(|i| (i as u8, chunk_counts[i])),
        texture_names: texture_names.clone(),
        marking_polys,
    })
}

/// Cache directory for imported (game-data -> YAML) files.
pub fn cache_dir() -> std::path::PathBuf {
    std::env::var("NFS4_CACHE")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| std::path::PathBuf::from("cache"))
}

/// Read the track environment from the YAML cache; on first use import the
/// original `TR.INI` once and write `cache/env/<TRACK>.yaml`. After that the
/// runtime no longer parses INI for environment data.
fn load_env(game: &GameData, dir: &str, name: &str) -> TrackEnv {
    // The retail build ships day / night / night-wet variants of TR.INI
    // (Tr.ini, TrN.ini, TrNW.ini); `NFS4_ENV_VARIANT=TRN|TRNW` selects one.
    let variant = std::env::var("NFS4_ENV_VARIANT")
        .ok()
        .map(|v| v.to_ascii_uppercase())
        .filter(|v| !v.is_empty());
    let ini_name = variant.clone().unwrap_or_else(|| "TR".to_string());
    let cache_name = match &variant {
        Some(v) => format!("{}_{}", name.to_ascii_uppercase(), v),
        None => name.to_ascii_uppercase(),
    };
    let path = cache_dir().join("env").join(format!("{cache_name}.yaml"));
    if let Ok(text) = std::fs::read_to_string(&path) {
        match serde_yaml::from_str::<TrackEnv>(&text) {
            Ok(mut env) => {
                // Older caches predate the slice fog regions; refresh them once
                // from TR.INI so the renderer sees the full environment.
                if env.fog_regions.is_empty() {
                    if let Ok(b) = game.read(&format!("{dir}/{ini_name}.INI")) {
                        let fresh = parse_env(&String::from_utf8_lossy(&b));
                        if !fresh.fog_regions.is_empty() {
                            env.fog_regions = fresh.fog_regions;
                            if let Ok(text) = serde_yaml::to_string(&env) {
                                let _ = std::fs::write(&path, text);
                            }
                            log::info!(
                                "track {name}: cached env refreshed with {} fog regions",
                                env.fog_regions.len()
                            );
                        }
                    }
                }
                log::info!("track {name}: environment from {}", path.display());
                return env;
            }
            Err(e) => log::warn!("track {name}: bad {}: {e}", path.display()),
        }
    }
    let env = game
        .read(&format!("{dir}/{ini_name}.INI"))
        .ok()
        .map(|b| parse_env(&String::from_utf8_lossy(&b)))
        .unwrap_or_default();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_yaml::to_string(&env) {
        Ok(text) => match std::fs::write(&path, text) {
            Ok(()) => log::info!(
                "track {name}: imported {ini_name}.INI -> {} (INI is now import-only)",
                path.display()
            ),
            Err(e) => log::warn!("track {name}: cannot write {}: {e}", path.display()),
        },
        Err(e) => log::warn!("track {name}: cannot serialise env: {e}"),
    }
    env
}

impl TrackEnv {
    /// Exponential fog coefficient the retail renderer ends up with.
    ///
    /// `sub_4CD4A0` computes `end = (int)((1 - fogHorizon) * hrzfRadius * 0.01)`
    /// and `sub_4BFBB0` sets `FOG_DENSITY` to `end * 5 * clamp(100 - fogDensity,
    /// 1, 100)`; THRASH reads an integer there as a divisor, so the coefficient is
    /// one over that product. HILLS (30%, 0.75, 1200) gives 1/1050.
    pub fn fog_coefficient(&self) -> f32 {
        let end = ((1.0 - self.fog_horizon) * self.hrzf_radius * 0.01).max(1.0);
        let inv = (100.0 - self.fog_density).clamp(1.0, 100.0);
        let divisor = (end * 5.0 * inv).max(1.0);
        1.0 / divisor
    }
}

/// Parse a track `TR.INI` environment block (exposed for tests/tools).
pub fn parse_env(text: &str) -> TrackEnv {
    let ini = Ini::parse(text);
    let mut env = TrackEnv::default();
    env.sky_top = ini.rgb("strip", "hrzSkyTopColor", env.sky_top);
    env.sky_bottom = ini.rgb("strip", "hrzEarthBotColor", env.sky_bottom);
    env.fog_color = ini.rgb("fog", "fogColor", env.fog_color);
    env.fog_density = ini.f32("fog", "fogDensity", env.fog_density);
    env.fog_horizon = ini.f32("fog", "fogHorizon", env.fog_horizon);
    env.hrzf_radius = ini.f32("strip12", "hrzfRadius", env.hrzf_radius);
    env.horizon_offset = ini.f32("strip", "hrzBottomYOff", 0.0);
    env.sun_color = ini.rgb("strip", "hrzSunColor", env.sun_color);
    env.sun_angle = ini.f32("strip", "hrzAngle", env.sun_angle);
    env.cloud_bright = ini
        .i32("clouds", "cloudBright", env.cloud_bright as i32)
        .clamp(0, 255) as u8;
    env.wind_speed = ini.f32("clouds", "windSpeed", env.wind_speed);
    env.ambient = [
        ini.i32("light", "AmbientRed", env.ambient[0] as i32)
            .clamp(0, 255) as u8,
        ini.i32("light", "AmbientGreen", env.ambient[1] as i32)
            .clamp(0, 255) as u8,
        ini.i32("light", "AmbientBlue", env.ambient[2] as i32)
            .clamp(0, 255) as u8,
    ];
    env.sun_theta = ini.f32("sun", "angleTheta", env.sun_theta);
    env.sun_rho = ini.f32("sun", "angleRho", env.sun_rho);
    env.light_theta = ini.f32("light", "lightTheta", env.light_theta);
    env.light_rho = ini.f32("light", "lightRho", env.light_rho);
    if let Some(rgba) = ini.rgba("light", "carshadow") {
        env.car_shadow = rgba;
    }
    // Slice-ranged fog regions (`fogNumRegions` blocks).
    let n = ini.i32("fog", "fogNumRegions", 0).clamp(0, 32) as usize;
    for i in 0..n {
        let sec = format!("fog region {i}");
        let mut r = FogRegion {
            start_slice: ini.f32(&sec, "startSlice", 0.0),
            start_color: ini.rgb(&sec, "s_color", env.fog_color),
            start_density: ini.f32(&sec, "s_density", env.fog_density),
            center_slice: ini.f32(&sec, "centerSlice", 0.0),
            center_color: ini.rgb(&sec, "c_color", env.fog_color),
            center_density: ini.f32(&sec, "c_density", env.fog_density),
            end_slice: ini.f32(&sec, "endSlice", 0.0),
            end_color: ini.rgb(&sec, "e_color", env.fog_color),
            end_density: ini.f32(&sec, "e_density", env.fog_density),
        };
        if r.end_slice > r.start_slice {
            r.center_slice = r.center_slice.clamp(r.start_slice, r.end_slice);
            env.fog_regions.push(r);
        }
    }
    env
}

/// Emit one of HILLS' retail XObjChunk-2 billboard cards.
///
/// Only `objects[2]`, `kind == 2`, 4 vertices / 1 polygon, raw texture field
/// 140/141 are in this family (137 objects in HILLS). The journal renders
/// them with the adjacent FSH content 144/145 (TRF1/TRF2), a +4 variant
/// dereference relative to the stored field. The local quad already carries
/// the baked yaw; the engine adds it to the camera-facing right vector via
/// `Billboard::yaw` and rotates the *local* vertices, matching 17/17 journal
/// quads to 0.01 degrees. Returns false for every other object.
fn skip_object4_raw_texture(poly: &Polygon) -> bool {
    match std::env::var("NFS4_FRD_SKIP_OBJECT4_RAW_TEX") {
        Ok(v) => {
            let low = v.trim().to_ascii_lowercase();
            if low == "1" || low == "true" {
                return matches!(poly.texture_index(), 139 | 123 | 131);
            }
            low.split(',')
                .filter_map(|x| x.trim().parse::<u16>().ok())
                .any(|t| t == poly.texture_index() as u16)
        }
        Err(_) => false,
    }
}

/// Round 590 debug-only: parse `NFS4_FRD_SECTOR_VISIBLE_SET` into the allowed
/// block set.  Mirrors the engine's existing parsing for the static-quad
/// sector filter and the object-billboard block filter:
///   union/1/true/all -> 0..=7 + 130..=135
///   view0/main       -> 0..=7 + 133..=135
///   view1/mirror     -> 130..=133
///   none/0/false/""  -> disabled
///   anything else    -> comma separated numeric block list
/// Unset returns None (default behavior unchanged).
fn sector_visible_allowed_debug() -> Option<std::collections::HashSet<u16>> {
    let v = std::env::var("NFS4_FRD_SECTOR_VISIBLE_SET").ok()?;
    let low = v.trim().to_ascii_lowercase();
    match low.as_str() {
        "union" | "1" | "true" | "all" => Some((0u16..=7).chain(130..=135).collect()),
        "view0" | "main" => Some((0u16..=7).chain([133, 134, 135]).collect()),
        "view1" | "mirror" => Some([130u16, 131, 132, 133].into_iter().collect()),
        "none" | "0" | "false" | "" => None,
        _ => Some(
            low.split(',')
                .filter_map(|x| x.trim().parse::<u16>().ok())
                .collect(),
        ),
    }
}

fn emit_trf_object_billboard(
    mesh: &mut TrackMesh,
    batches: &mut Vec<TrackBatch>,
    obj: &frd::Object,
    texture_names: &[String],
) -> bool {
    if obj.object_chunk != 2
        || obj.kind != 2
        || obj.vertices.len() != 4
        || obj.polygons.len() != 1
        || obj.shading.len() < 4
    {
        return false;
    }
    let actual_tex = match obj.polygons[0].texture_index() {
        140 => 144u32,
        141 => 145u32,
        _ => return false,
    };
    let is_trf = texture_names
        .get(actual_tex as usize)
        .map(|n| n.starts_with("TRF"))
        .unwrap_or(false);
    if !is_trf {
        return false;
    }
    let v = &obj.vertices;
    if obj.polygons[0].v.iter().any(|&i| i as usize >= v.len()) {
        return false;
    }
    let half_w = (v[0][0] * v[0][0] + v[0][2] * v[0][2]).sqrt();
    if !(half_w > 0.0) {
        return false;
    }
    let yaw = v[0][2].atan2(v[0][0]);
    let min_y = v.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
    let max_y = v.iter().map(|p| p[1]).fold(f32::NEG_INFINITY, f32::max);
    let half_h = ((max_y - min_y) * 0.5).max(0.05);
    let center = [
        obj.position[0],
        obj.position[1] + (min_y + max_y) * 0.5,
        obj.position[2],
    ];
    // Engine Billboard corners are 0=(-x,-y), 1=(+x,-y), 2=(+x,+y), 3=(-x,+y);
    // the journal vertex order is corner [2,3,0,1] (an involution). The UVs
    // and per-vertex shading follow the journal: v0=(0,0) top, v1=(1,0),
    // v2=(1,1) bottom, v3=(0,1).
    // Round 590: push the vertices in that journal order (v0..v3) instead of
    // engine-corner order.  The unordered triangle set is unchanged (cyclic
    // rotations), so unclipped quads stay matched; but the CPU clip polygon
    // starts from the source triangle's last vertex, and the tick451 TRF2
    // clipped quad (oracle P327 draw430, 9v/3tri) only reproduces the retail
    // triangles when the source triangles are (j0,j1,j2)/(j0,j2,j3).
    const CORNER_TO_JOURNAL: [usize; 4] = [2, 3, 0, 1];
    let local0 = [
        obj.position[0] + v[0][0],
        obj.position[1] + v[0][1],
        obj.position[2] + v[0][2],
    ];
    let local1 = [
        obj.position[0] + v[1][0],
        obj.position[1] + v[1][1],
        obj.position[2] + v[1][2],
    ];
    let local2 = [
        obj.position[0] + v[2][0],
        obj.position[1] + v[2][1],
        obj.position[2] + v[2][2],
    ];
    let normal = face_normal(local0, local1, local2);
    let base = mesh.vertices.len() as u32;
    for j in 0..4usize {
        let corner = CORNER_TO_JOURNAL[j];
        let uv = match j {
            0 => [0.0, 0.0],
            1 => [1.0, 0.0],
            2 => [1.0, 1.0],
            _ => [0.0, 1.0],
        };
        mesh.vertices.push(TrackVertex {
            position: center,
            normal,
            uv,
            // Round 319: journal TRF quad colours are the FRD object's
            // `obj.shading` in reverse order (17/17 full journal TRF draws:
            // journal[0..4] == shading[3], shading[2], shading[1], shading[0]).
            // The previous straight j mapping put the dark 0xFF414683 corner
            // on the white side and shifted the top interpolation by ~1-2/255.
            color: obj.shading[3 - j],
            decal: false,
            unlit: false,
            smooth_shading: true,
            billboard: Some(BillboardVertex {
                center,
                half_w,
                half_h,
                corner: corner as u8,
                yaw,
                // Round 660: retail record order is [poly.v[1], poly.v[0],
                // poly.v[3], poly.v[2]] (= the journal vertex order [j0..j3]
                // verified in Round 590). The raw local vertex is the one the
                // billboard rotation actually transforms (sub_53A0A0).
                retail_local: Some(v[obj.polygons[0].v[[1, 0, 3, 2][j]] as usize]),
                retail_origin: Some(obj.position),
            }),
            retail_object_local: None,
            retail_object_origin: None,
        });
    }
    batches.push(TrackBatch {
        texture: actual_tex,
        indices: vec![base, base + 1, base + 2, base, base + 2, base + 3],
        alpha_test: true,
        center: obj.position,
        lod: 0,
        decal: false,
        overlay: false,
        object_billboard: true,
        object_block_idx: None,
        block: None,
        anim: None,
    });
    true
}

/// Emit HILLS' XObjChunk-2 lamp-post billboards (`LMP1`/`LMP4`).
///
/// The 68 kind-2 chunk-2 objects with raw texture 70/71 are 6-vertex lamp
/// models: quad `v=[3,2,0,1]` (LMP1, local y 0..5.7236) and quad
/// `v=[4,5,2,3]` (LMP4, local y 5.7236..7.0877). Round-312 numeric evidence:
/// the pairfinal journal draws all 18 visible lamp quads as Y-axis
/// billboards. Every projected corner matches the billboard formula
/// (center = object position with local-y midpoint, half_w = |local v0.xz|,
/// half_h = local y span/2, yaw = atan2(v0.z, v0.x) = 11.901 deg) to <=0.046
/// px, the same subpixel floor as static geometry, whereas the unrotated FRD
/// quads miss the journal vertices by up to 0.29 px and let GRB1/SN5A win 6
/// dense 240x136 grid points. The same baked-local-yaw rule is already used
/// for the TRF chunk-2 cards above.
fn emit_lmp_object_billboard(
    mesh: &mut TrackMesh,
    batches: &mut Vec<TrackBatch>,
    obj: &frd::Object,
    texture_names: &[String],
) -> bool {
    if obj.object_chunk != 2 || obj.kind != 2 || obj.vertices.len() < 4 || obj.polygons.is_empty() {
        return false;
    }
    let v = &obj.vertices;
    let half_w = (v[0][0] * v[0][0] + v[0][2] * v[0][2]).sqrt();
    if !(half_w > 0.0) {
        return false;
    }
    let yaw = v[0][2].atan2(v[0][0]);
    // Validate every polygon before emitting anything (all-or-nothing).
    let mut polys = Vec::with_capacity(obj.polygons.len());
    for poly in &obj.polygons {
        let tex = polygon_content_index(poly.texture_index());
        let name = texture_names
            .get(tex as usize)
            .map(String::as_str)
            .unwrap_or("");
        if !name.starts_with("LMP") {
            return false;
        }
        let mut sorted = poly.v;
        sorted.sort_unstable();
        if sorted[0] == sorted[1]
            || sorted[1] == sorted[2]
            || sorted[2] == sorted[3]
            || sorted[3] as usize >= v.len()
        {
            return false;
        }
        polys.push((tex, poly.v));
    }
    // Engine Billboard corners are 0=(-x,-y), 1=(+x,-y), 2=(+x,+y), 3=(-x,+y);
    // the journal vertex order is corner [2,3,0,1]. UVs follow the journal:
    // v0=(0,0) top, v1=(1,0), v2=(1,1) bottom, v3=(0,1).
    const CORNER_TO_JOURNAL: [usize; 4] = [2, 3, 0, 1];
    for (tex, pv) in polys {
        let min_y = pv
            .iter()
            .map(|&i| v[i as usize][1])
            .fold(f32::INFINITY, f32::min);
        let max_y = pv
            .iter()
            .map(|&i| v[i as usize][1])
            .fold(f32::NEG_INFINITY, f32::max);
        let half_h = ((max_y - min_y) * 0.5).max(0.05);
        let center = [
            obj.position[0],
            obj.position[1] + (min_y + max_y) * 0.5,
            obj.position[2],
        ];
        let w = |i: u16| {
            [
                obj.position[0] + v[i as usize][0],
                obj.position[1] + v[i as usize][1],
                obj.position[2] + v[i as usize][2],
            ]
        };
        let normal = face_normal(w(pv[0]), w(pv[1]), w(pv[2]));
        let base = mesh.vertices.len() as u32;
        // Round 735: emit the four vertices in retail's record order
        // `j = 0..3` (uv (0,0),(1,0),(1,1),(0,1)), with corner =
        // CORNER_TO_JOURNAL[j].  The previous loop emitted them in corner
        // order, which put the first triangle's root on uv(1,1) instead of
        // uv(0,0): same geometry, but a cyclic rotation of every triangle.
        // The oracle tick640 ev872 (LMP1, vtxOff 10116) VB stream is
        // (uv00,uv10,uv11)(uv00,uv11,uv01), i.e. exactly this order.
        for j in 0..4usize {
            let corner = CORNER_TO_JOURNAL[j];
            let uv = match j {
                0 => [0.0, 0.0],
                1 => [1.0, 0.0],
                2 => [1.0, 1.0],
                _ => [0.0, 1.0],
            };
            mesh.vertices.push(TrackVertex {
                position: center,
                normal,
                uv,
                color: obj.shading.get(j).copied().unwrap_or(0xFFFF_FFFF),
                decal: false,
                unlit: false,
                smooth_shading: true,
                billboard: Some(BillboardVertex {
                    center,
                    half_w,
                    half_h,
                    corner: corner as u8,
                    yaw,
                    // Round 660: same record order as TRF; `j` is the journal
                    // vertex index for this emitted corner.
                    retail_local: Some(v[pv[[1, 0, 3, 2][j]] as usize]),
                    retail_origin: Some(obj.position),
                }),
                retail_object_local: None,
                retail_object_origin: None,
            });
        }
        batches.push(TrackBatch {
            texture: tex,
            indices: vec![base, base + 1, base + 2, base, base + 2, base + 3],
            alpha_test: true,
            center: obj.position,
            lod: 0,
            decal: false,
            overlay: false,
            object_billboard: true,
            object_block_idx: None,
            block: None,
            anim: None,
        });
    }
    true
}

/// Round 737: tag the vertices added by an object emission with its retail
/// depth-list layer.  `sub_437770` appends `block.objects` chunk `k`
/// (`sub_436A20`) to the same depth-list as static chunk `7 + k`, and the two
/// global object arrays go to the layer-9 list (`&v37`).  The high word stays
/// `u16::MAX` (no block provenance) so the R655 block gate / R700 block order
/// keep ignoring these vertices; the chunk byte carries the retail layer.
fn tag_object_provenance(mesh: &mut TrackMesh, old_vertices: usize, layer: u8) {
    if mesh.static_poly_sources.len() < old_vertices {
        mesh.static_poly_sources.resize(old_vertices, (u16::MAX, 0));
    }
    let n = mesh.vertices.len();
    mesh.static_poly_sources.resize(n, (u16::MAX, layer));
}

fn flush_batches(
    out: &mut Vec<TrackBatch>,
    buckets: BTreeMap<u32, Vec<u32>>,
    anims: &BTreeMap<u32, TextureAnim>,
    texture_names: &[String],
    texture_cutout: &[bool],
    center: [f32; 3],
    block: Option<u16>,
) {
    for (key, indices) in buckets {
        let texture = key / 8;
        let lod = ((key % 8) / 2) as u8;
        let overlay = key % 2 == 1;
        let name = texture_names
            .get(texture as usize)
            .map(String::as_str)
            .unwrap_or("");
        let decal = (name.starts_with("ZR") && !name.eq_ignore_ascii_case("ZR01"))
            || name.starts_with("HZ");
        // Round 702: retail's props criterion is the material flags byte bit
        // 4 set by sub_532920 when the decoded texture has a transparent
        // (alpha==0) texel -- see `texture_cutout` above.  The old name
        // heuristic misclassified STRF as alpha (42 tris, retail static) and
        // missed the cutout entries SSMX/SSBK/SNGP and INF2.  This flag also
        // drives the scene_order props phase in the engine.
        let alpha_test = texture_cutout
            .get(texture as usize)
            .copied()
            .unwrap_or(false);
        if indices.is_empty() {
            continue;
        }
        // SHD* are baked shadow polygons; drawing them opaque produced black
        // holes. Skip them until a proper multiply/soft-shadow path exists.
        // Round 309: TRB*/TRF* were previously skipped as "backdrop planes",
        // but the numeric FRD texture remap (`frd_texture_to_content_index`)
        // shows journal-visible content TRB1..4/TRF1..2 on static polygons
        // (e.g. draws 1678/1682 at interior grid points). Do not drop them
        // here; visibility is decided by the normal cull rules.
        if let Ok(skip) = std::env::var("NFS4_BACKDROP_SKIP") {
            if skip
                .split(',')
                .any(|p| !p.is_empty() && name.starts_with(p.trim()))
            {
                continue;
            }
        }
        if let Ok(skip) = std::env::var("NFS4_SKIP_TEX") {
            if name.starts_with(&skip) {
                continue;
            }
        }
        if let Ok(only) = std::env::var("NFS4_ONLY_TEX") {
            if !name.starts_with(&only) {
                continue;
            }
        }
        out.push(TrackBatch {
            texture,
            indices,
            alpha_test,
            decal,
            center,
            lod,
            overlay,
            object_billboard: false,
            object_block_idx: None,
            block,
            anim: anims.get(&key).copied(),
        });
    }
}

fn is_foliage(name: &str) -> bool {
    [
        "FTS", "FTR", "FTY", "TRE", "TRB", "TRF", "BRD", "HAY", "GRS", "LFT", "TUA", "CAC",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

/// Round 660: the sign/banner card table in `emit_polygon` applies to
/// STR2/STR3 (not STRF).
/// HILLS STRF (FSH136, raw FRD texture 132) is not a banner: its polygons use
/// the ordinary `frd_static_local_uv` table (texflags 0 -> table 0x00).
///
/// Round 662: HILLS STR1 is not a banner either.  TR.FRD block 3 object chunk
/// 0, kind 4, polygon 1 (texture raw 129 -> FSH133 STR1) has texflags 0x10.
/// The retail journal draw 1600 (`slot 174`) contains the same quad unclipped
/// at 4K with vertex order (slot1, slot0, slot3, slot2) and UVs
/// (1,0) (0,0) (0,1) (1,1) -> by slot n=0..3 that is exactly
/// `frd_static_local_uv(0x10, n)` = (0,0)(1,0)(1,1)(0,1), not the sign table.
/// The gate's 6 remaining STR1 UV misses were all this clipped quad.
fn is_sign_card_texture(name: &str) -> bool {
    name.starts_with("STR")
        && !name.eq_ignore_ascii_case("STRF")
        && !name.eq_ignore_ascii_case("STR1")
}

/// Round 662 rollback switch: `NFS4_STR1_FIX=0` puts STR1 back on the old
/// sign-card UV table (the Round 661 numbers).
fn str1_fix_enabled() -> bool {
    match std::env::var("NFS4_STR1_FIX") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    }
}

/// Round 660 rollback switch: `NFS4_STRF_FIX=0` restores the old sign-card UV
/// table and position shade smoothing for STRF (the pre-Round-660 numbers).
fn strf_fix_enabled() -> bool {
    match std::env::var("NFS4_STRF_FIX") {
        Ok(v) => !(v == "0" || v.eq_ignore_ascii_case("false")),
        Err(_) => true,
    }
}

/// Per-tree UVs for long vegetation strips: repeat the tree card every ~5 m
/// horizontally and map the quad height to 0..1 so the trunk sits on the ground.
fn foliage_strip_uv(corners: &[[f32; 3]; 4], pos: [f32; 3], min_y: f32, max_y: f32) -> [f32; 2] {
    let dx = corners[1][0] - corners[0][0];
    let dz = corners[1][2] - corners[0][2];
    let len = (dx * dx + dz * dz).sqrt().max(0.001);
    let (ux, uz) = (dx / len, dz / len);
    let along = (pos[0] - corners[0][0]) * ux + (pos[2] - corners[0][2]) * uz;
    let h = (max_y - min_y).max(0.001);
    [along / 12.0, (pos[1] - min_y) / h]
}

/// Runtime FSH content index for a normal FRD polygon (frame 0).
///
/// This is only the four-FSH-skip remap; the old HILLS special case
/// `raw 59 + animflags 43 -> content 61 (FLG3)` came from the pairfinal journal
/// and hardcoded one animation frame as if it were static.  The retail rule
/// (`sub_434690`: `material = raw + (tick / (animflags>>3)) % (animflags&7)`)
/// is carried on `TrackBatch::anim` and resolved at draw time against the
/// 64 Hz tick; at tick 451 the frame is 0 -> content 59 (FLG1), which is what
/// the tick-451 oracle texture (image 1036) contains.
fn polygon_content_index(raw: u32) -> u32 {
    frd::frd_texture_to_content_index(raw)
}

#[allow(clippy::too_many_arguments)]
fn emit_polygon(
    mesh: &mut TrackMesh,
    buckets: &mut BTreeMap<u32, Vec<u32>>,
    anims: &mut BTreeMap<u32, TextureAnim>,
    poly: &Polygon,
    src_tag: u8,
    vertices: &[[f32; 3]],
    shading: &[u32],
    offset: [f32; 3],
    kind4_origin: Option<[f32; 3]>,
    texture_names: &[String],
    road: &[RoadSample],
    arc: &[f32],
) {
    // Lane polygons (bit 11) do not index the FSH directory: on UK their low
    // bits point at HZ01..HZ09 horizon swatches (green/blue 1x1 texels), which
    // renders as huge coloured triangles. The real mapping is still unknown,
    // so skip them until the D3D road path is recovered (see docs/ASSET_FORMATS.md).
    if let Ok(skip) = std::env::var("NFS4_SKIP_SRC") {
        if skip.parse::<u8>().ok() == Some(src_tag) {
            return;
        }
    }
    if src_tag == 7 && poly.texflags & 16 != 0 && std::env::var("NFS4_SKIP_CHUNK7_TF16").is_ok() {
        // Diagnostic: block133 chunk7 tf16 walls are layered MU11/OVR1/OVR2
        // polygons that cover a sky-only journal row; test whether retail
        // suppresses the tf16 subset while keeping other chunk7 geometry.
        return;
    }
    // Raw field 147 resolves (after the four skipped FSH entries) to FSH151
    // ZR01. Round 659: on the HILLS pairfinal frame the retail ZR01 surface is
    // the FRD chunk-4 road mesh (160 quads = 320 tris in the visible sector
    // blocks), not the rebuilt `retail_road` ribbon. Unskipping these
    // polygons (and dropping the ribbon) makes the static projection path see
    // the original f32 world positions: P327 rhw 18719 -> 19460. Scope the
    // change to the byte-verified HILLS VRoad array; `NFS4_ROAD_FRD_GEOM=0`
    // restores the old skip + procedural ribbon.
    if !poly.is_lane() && poly.texture_index() == 147 && !hills_frd_road_geom(road) {
        return;
    }
    if src_tag == 7 && std::env::var("NFS4_SKIP_CHUNK7_WALLS").is_ok() {
        let content = polygon_content_index(poly.texture_index());
        let n = texture_names
            .get(content as usize)
            .map(String::as_str)
            .unwrap_or("");
        // Diagnostic: drop only the opaque wall layers (MU11/OVR2) of chunk7,
        // keep the OVR1 overlay that journal texture122 corresponds to.
        if n == "MU11" || n == "OVR2" {
            return;
        }
    }
    let overlay = poly.is_lane();
    // Chunk-6 HZ colour patches are ground tints; blending them naively paints
    // green/black rectangles over the road, so keep them off until the original
    // ground-decal pass is recovered.
    if overlay {
        if std::env::var("NFS4_LANE_STATS").is_ok() {
            // All HILLS lane polygons carry texture = 0x800 (the lane flag alone)
            // with texflags/anim zero, i.e. no texture index at all: the layer is
            // geometry-only, not the missing foliage.
            let name = texture_names
                .get((poly.texture / 8) as usize)
                .map(String::as_str)
                .unwrap_or("?");
            log::info!(
                "lane poly tex {} ({}) texflags {} anim {}",
                poly.texture / 8,
                name,
                poly.texflags,
                poly.animflags
            );
        }
        return;
    }
    let idx = poly.v;
    if idx.iter().any(|&i| i as usize >= vertices.len()) {
        return;
    }
    let p = |i: u16| -> [f32; 3] {
        let v = vertices[i as usize];
        [v[0] + offset[0], v[1] + offset[1], v[2] + offset[2]]
    };
    let (p0, p1, p2) = (p(idx[0]), p(idx[1]), p(idx[2]));
    // Raw FRD texture fields skip the four FSH `misc[0]==64 / "d>"` entries.
    // Numerical proof: Round-309 `variants_report.md` / `retail_variant.rs`
    // (1,055/1,057 clean ordinary-polygon draws; the other two are the
    // FLG1/animflags=43 animation resolved through TrackBatch::anim).
    let content_index = polygon_content_index(poly.texture_index());
    // Round 703: retail sub_434690 texture animation (frame 0 is the base
    // content above).  Only when animflags != 0 and the UV-scroll bit
    // (texflags & 0x20) is clear; those UV-scroll records instead add to the
    // UVs (handled by the object-billboard path).
    let anim = if poly.animflags != 0 && poly.texflags & 0x20 == 0 {
        let step = (poly.animflags >> 3) as u32;
        let count = (poly.animflags & 7) as u32;
        if step > 0 && count > 0 {
            Some(TextureAnim {
                raw: poly.texture_index(),
                step,
                count,
            })
        } else {
            None
        }
    } else {
        None
    };
    let tex_name = texture_names
        .get(content_index as usize)
        .map(String::as_str)
        .unwrap_or("");
    let strf_fix = strf_fix_enabled();
    let str1_fix = str1_fix_enabled();
    // Debug: force one ZR texture on every road surface (e.g. ZR21) to study
    // marking tiles; env-only so it cannot leak into shipped YAML config.
    let road_override: Option<u32> = std::env::var("NFS4_ROAD_TEXTURE").ok().and_then(|want| {
        if tex_name.starts_with("ZR") {
            texture_names
                .iter()
                .position(|n| n.eq_ignore_ascii_case(&want))
                .map(|i| i as u32)
        } else {
            None
        }
    });
    let mut tex_index = road_override.unwrap_or(content_index);
    let ovr1_mode = std::env::var("NFS4_OVR1_ON_MU11_TF16").unwrap_or_default();
    if !ovr1_mode.is_empty()
        && content_index == 78
        && (ovr1_mode == "all" || poly.texflags & 16 != 0)
    {
        // Diagnostic: journal texture122 content matches FSH78 OVR1, and
        // inverted draw1132 vertices sit at MU11 wall height; test whether
        // MU11 tf16 walls should be textured as OVR1.
        tex_index = 78;
    }
    let normal = face_normal(p0, p1, p2);
    let quad = idx[3] != idx[2] && idx[3] != idx[0];

    let base = mesh.vertices.len() as u32;
    let corners = if quad {
        [p0, p1, p2, p(idx[3])]
    } else {
        [p0, p1, p2, p0]
    };
    // Long TRE strips are rows of trees in the data; split them into one card
    // per ~5 m so each segment billboards as an individual tree (the reference
    // shows spaced trees, not a continuous green wall).
    if quad && tex_name.starts_with("TRE") {
        let dx = corners[1][0] - corners[0][0];
        let dz = corners[1][2] - corners[0][2];
        let len = (dx * dx + dz * dz).sqrt();
        if len > 7.0 {
            let n = ((len / 5.0).round() as usize).clamp(2, 16);
            let lod = match poly.chunk {
                0 => 0u8, // low detail
                2 => 1u8, // mid detail
                4 => 2u8, // high detail
                _ => 3u8, // detail layers (objects, decals) always drawn
            };
            let list = buckets.entry(tex_index * 8 + lod as u32 * 2).or_default();
            for k in 0..n {
                let t0 = k as f32 / n as f32;
                let t1 = (k + 1) as f32 / n as f32;
                let lerp = |a: [f32; 3], b: [f32; 3], t: f32| {
                    [
                        a[0] + (b[0] - a[0]) * t,
                        a[1] + (b[1] - a[1]) * t,
                        a[2] + (b[2] - a[2]) * t,
                    ]
                };
                let bottom0 = lerp(corners[0], corners[1], t0);
                let bottom1 = lerp(corners[0], corners[1], t1);
                let top0 = lerp(corners[3], corners[2], t0);
                let top1 = lerp(corners[3], corners[2], t1);
                let sub = [bottom0, bottom1, top1, top0];
                let center = [
                    (bottom0[0] + bottom1[0] + top0[0] + top1[0]) * 0.25,
                    (bottom0[1] + bottom1[1] + top0[1] + top1[1]) * 0.25,
                    (bottom0[2] + bottom1[2] + top0[2] + top1[2]) * 0.25,
                ];
                let half_w =
                    ((bottom1[0] - bottom0[0]).powi(2) + (bottom1[2] - bottom0[2]).powi(2)).sqrt()
                        * 0.5;
                let half_h = ((top0[1] - bottom0[1]).abs()).max(0.2) * 0.5;
                let color = shading.get(idx[0] as usize).copied().unwrap_or(0xFFFF_FFFF);
                let start = mesh.vertices.len() as u32;
                for (c, pos) in sub.iter().enumerate() {
                    mesh.vertices.push(TrackVertex {
                        position: *pos,
                        normal: [0.0, 1.0, 0.0],
                        uv: match c {
                            0 => [0.0, 1.0],
                            1 => [1.0, 1.0],
                            2 => [1.0, 0.0],
                            _ => [0.0, 0.0],
                        },
                        color,
                        decal: false,
                        unlit: true,
                        smooth_shading: true,
                        billboard: Some(BillboardVertex {
                            center,
                            half_w: half_w.max(0.2),
                            half_h,
                            corner: c as u8,
                            yaw: 0.0,
                            retail_local: None,
                            retail_origin: None,
                        }),
                        retail_object_local: None,
                        retail_object_origin: None,
                    });
                }
                list.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
            }
            return;
        }
    }
    // Only short tree cards are billboarded; long hedgerow/forest strips must
    // stay in world space (rotating them around their centre produced giant
    // swinging "green walls").
    let card_w =
        ((corners[0][0] - corners[2][0]).powi(2) + (corners[0][2] - corners[2][2]).powi(2)).sqrt();
    let card_h = (corners[2][1] - corners[0][1]).abs();
    if std::env::var("NFS4_FOLIAGE_STATS").is_ok() && is_foliage(tex_name) {
        log::info!(
            "foliage card {tex_name} quad {quad} w {card_w:.1} h {card_h:.1} billboard {}",
            quad && card_w <= 14.0 && card_h <= 18.0
        );
    }
    // Lifting these limits changes nothing measurable (2.9 percent foliage either
    // way), so the 66 cards they reject are not what the reference's treeline is.
    // Content-correct TRB/TRF static backdrop polygons are large world-space
    // sheets (journal-visible TRB1/TRB3); only chunk-2 XObj TRF cards are
    // billboards (handled in `emit_trf_object_billboard`). Do not rotate the
    // static TRB/TRF polygons as generic foliage cards.
    // Round 319 numeric evidence: journal TRE1/TRE2 are *static world-space*
    // quads, not camera-facing billboards.  With NFS4_NO_BILLBOARD=1 all 21
    // journal TRE full quads' four screen corners appear in the trace with
    // identical x/y/z/rhw/color, while the billboarded engine quads have the
    // same centre but wrong widths (e.g. journal 6.6 px vs engine 23 px at
    // draw1573) and hence different diagonals/colours.  Keep TRF/LMP object
    // billboards; only the generic TRE cards stay in world space.
    let billboard = if quad
        && is_foliage(tex_name)
        && !tex_name.starts_with("TRE")
        && !tex_name.starts_with("TRB")
        && !tex_name.starts_with("TRF")
        && card_w <= 14.0
        && card_h <= 18.0
    {
        let n = 4usize;
        let center = corners[..n].iter().fold([0.0f32; 3], |mut a, p| {
            a[0] += p[0] / n as f32;
            a[1] += p[1] / n as f32;
            a[2] += p[2] / n as f32;
            a
        });
        let min_y = corners[..n]
            .iter()
            .map(|p| p[1])
            .fold(f32::INFINITY, f32::min);
        let max_y = corners[..n]
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        let half_h = ((max_y - min_y) * 0.5).max(0.05);
        let mut half_w = 0.0f32;
        for i in 0..n {
            for j in i + 1..n {
                let d = ((corners[i][0] - corners[j][0]).powi(2)
                    + (corners[i][2] - corners[j][2]).powi(2))
                .sqrt();
                half_w = half_w.max(d * 0.5);
            }
        }
        Some((center, half_w.max(0.05), half_h))
    } else {
        None
    };
    for (n, pos) in corners.iter().take(if quad { 4 } else { 3 }).enumerate() {
        let mut color = if n == 0 {
            shading.get(idx[0] as usize).copied()
        } else {
            shading.get(idx[n] as usize).copied()
        };
        let cmin_y = corners.iter().map(|p| p[1]).fold(f32::INFINITY, f32::min);
        let cmax_y = corners
            .iter()
            .map(|p| p[1])
            .fold(f32::NEG_INFINITY, f32::max);
        if std::env::var("NFS4_SRC_ID").is_ok() {
            let palette = [
                0xFFFF_4040u32,
                0xFF40_FF40,
                0xFF40_40FF,
                0xFFFF_FF40,
                0xFFFF_40FF,
                0xFF40_FFFF,
                0xFFFF_8040,
                0xFF80_80FF,
                0xFFFF_FFFF,
            ];
            color = Some(palette[(src_tag as usize) % palette.len()]);
        }
        let uv = if is_sign_card_texture(tex_name)
            || (!str1_fix && tex_name.eq_ignore_ascii_case("STR1"))
            || (tex_name == "STRF" && !strf_fix)
        {
            // Signs/banners: the texture is one picture per quad, not a tiled
            // material (tiling turned sign boards into patterned walls).
            // Round 660: STRF is NOT a banner.  HILLS raw132 -> FSH136 STRF
            // polygons have texflags 0 and retail uses the ordinary
            // `frd_static_local_uv` table (0x00) with the same repeated-index
            // welding: 126/126 journal STRF vertices match, while the sign
            // table below is wrong for every one of them.
            match n {
                0 => [0.0, 1.0],
                1 => [1.0, 1.0],
                2 => [1.0, 0.0],
                _ => [0.0, 0.0],
            }
        } else if tex_name.starts_with("TRE") {
            // Round 319: journal static TRE card UVs, matched by world corner
            // to the FRD polygon vertex n (journal order is [n1,n0,n3,n2]).
            // Base table n=0..3 is [(0,0),(1,0),(1,1),(0,1)]; all 14 journal
            // quads with texflags&0x10==0 use U mirrored [1-u,v] (draw1615:
            // n0 is the top-right corner with uv(1,0)), while all 7 quads
            // with texflags&0x10 set use the base table (draw1591).
            let base = match n {
                0 => [0.0, 0.0],
                1 => [1.0, 0.0],
                2 => [1.0, 1.0],
                _ => [0.0, 1.0],
            };
            if poly.texflags & 0x10 != 0 {
                base
            } else {
                [1.0 - base[0], base[1]]
            }
        } else if tex_name.starts_with("OVR4") {
            // Round 320: tex125 = FSH81 OVR4. Journal draws 1148..1156 use
            // local quad UVs 0..1, not a world planar projection (the engine
            // default `planar_uv` gave huge values e.g. (-37.3, 3.6) at draw
            // 1148, so CLAMP_TO_EDGE sampled only a border texel).  Matched by
            // world corner: base n=0..3 -> [(0,0),(0,1),(1,1),(1,0)]; when
            // texflags&0x10 is set the journal V is flipped (draw1153
            // texflags 20: n0=(0,1); draw1152 texflags 12: n0=(0,0);
            // 1154/1156 texflags12 X, 1153/1155 texflags20 Y; also the
            // clipped 1148..1151 match the same rule on their known corners).
            let base = match n {
                0 => [0.0, 0.0],
                1 => [0.0, 1.0],
                2 => [1.0, 1.0],
                _ => [1.0, 0.0],
            };
            if poly.texflags & 0x10 != 0 {
                [base[0], 1.0 - base[1]]
            } else {
                base
            }
        } else if billboard.is_none() && is_foliage(tex_name) && corners[2][1] - corners[0][1] > 2.0
        {
            foliage_strip_uv(&corners, *pos, cmin_y, cmax_y)
        } else if billboard.is_some() {
            // Foliage/props: map the texture once across the quad instead of
            // tiling it every 2.5 m (tiling turned tree cards into "walls").
            match n {
                0 => [0.0, 1.0],
                1 => [1.0, 1.0],
                2 => [1.0, 0.0],
                _ => [0.0, 0.0],
            }
        } else if let Some(uv) = frd_static_local_uv(
            poly.texflags,
            // Round323: a few FRD polygons repeat the same vertex index in
            // `poly.v` (e.g. block133 chunk7 poly71 (155,155,151,152) OVR1
            // texflags 0 -> journal UV at both coincident corners is n0's
            // (1,0), not n1's (0,0); draw1143/1146 each had one wrong
            // vertex).  Retail stores the local UV per polygon corner after
            // welding identical FRD vertex indices to the first occurrence;
            // use that first-occurrence corner's table entry.
            (0..n).find(|&i| poly.v[i] == poly.v[n]).unwrap_or(n),
        ) {
            // Round 321: all remaining static FRD polygons (GRB1, SHDD,
            // OVR1, SN5A, SN05, INF2, GRC1, GRD1, RN01/03/25, CAS4, TRB1..4,
            // STRF, B5PT, BID1, FNC1, CLA*, FLG3, IGAT, SHDK/SHDM tf16, ...)
            // use the local quad UV table selected by texflags bits 2..4.
            // journal has no world-planar static UVs: 8097/8097 matched
            // non-degenerate journal triangles are exact with this table
            // (and 0 with the old planar_uv default).
            uv
        } else if (tex_name.starts_with("ZR")
            || tex_name.starts_with("WEL")
            || tex_name.starts_with("INF"))
            && !road.is_empty()
        {
            let cx = corners.iter().take(3).map(|p| p[0]).sum::<f32>() / 3.0;
            let cz = corners.iter().take(3).map(|p| p[2]).sum::<f32>() / 3.0;
            let (mut best, mut bd) = (0usize, f32::MAX);
            for (i, r) in road.iter().enumerate() {
                let d = (r.0[0] - cx).powi(2) + (r.0[2] - cz).powi(2);
                if d < bd {
                    bd = d;
                    best = i;
                }
            }
            let (rp, right, fwd, _lw, _rw) = road[best];
            let dx = pos[0] - rp[0];
            let dz = pos[2] - rp[2];
            let lateral = dx * right[0] + dz * right[2];
            let along = dx * fwd[0] + dz * fwd[2];
            // Tile the 32 px asphalt instead of stretching it across the whole
            // road. Sweeping against uk_road puts the optimum at ~12 m laterally
            // and ~32 m along the arc (fewer visible seams than 5/8), and the
            // INF* family is the other asphalt set the track uses.
            let along_scale = std::env::var("NFS4_ROAD_V")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(32.0);
            let lat_scale = std::env::var("NFS4_ROAD_U")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(12.0);
            [lateral / lat_scale, (arc[best] + along) / along_scale]
        } else {
            planar_uv(*pos, normal)
        };
        mesh.vertices.push(TrackVertex {
            position: *pos,
            normal,
            uv,
            color: color.unwrap_or(0xFFFF_FFFF),
            decal: tex_name.starts_with("ZR") && !tex_name.eq_ignore_ascii_case("ZR01"),
            unlit: tex_name.starts_with("HZ"),
            smooth_shading: tex_name != "STRF" || !strf_fix,
            billboard: billboard.map(|(center, half_w, half_h)| BillboardVertex {
                center,
                half_w,
                half_h,
                corner: n as u8,
                yaw: 0.0,
                retail_local: None,
                retail_origin: None,
            }),
            retail_object_local: kind4_origin.map(|_| vertices[idx[n] as usize]),
            retail_object_origin: kind4_origin,
        });
    }

    let lod = match poly.chunk {
        0 => 0u8, // low detail
        2 => 1u8, // mid detail
        4 => 2u8, // high detail
        _ => 3u8, // detail layers (objects, decals) always drawn
    };
    let bucket_key = tex_index * 8 + lod as u32 * 2 + overlay as u32;
    if let Some(a) = anim {
        anims.insert(bucket_key, a);
    }
    let list = buckets.entry(bucket_key).or_default();
    if quad {
        // Round 311: retail triangulates a quad with the OTHER diagonal.
        // Mapping each journal quad vertex back to the FRD polygon record by
        // projected screen position gives the vertex permutation
        // (v1, v0, v3, v2) for 1006/1006 unambiguous HILLS quads in
        // journal slots 54..196. Two more (draws 970/971) are tied votes
        // between two FRD polygon records and their candidate set includes
        // both (0,1,2,3) and (1,0,3,2); no draw is unambiguous for (0,1,2,3).
        // (Round311 quad_triangulation_stats.json.) Index buffer
        // (0,1,2, 0,2,3) therefore means triangles (v1,v0,v3) + (v1,v3,v2):
        // diagonal v1-v3, not the old
        // v0-v2 fan (and not the old guessed area-based strip reorder, which
        // only triggered on 3 of 34,944 HILLS quads and never matched this).
        // This raises the 240x136 top-pair mismatches 463 -> 459 and exact
        // clipped triangles 62 -> 863. It does NOT close the last RN03 point:
        // block135 chunk9 poly0 / draw1374 at (952, 563.82) lies 0.0002
        // barycentric inside triangle (v1,v0,v3) with journal vertices, but
        // the engine-projected vertices are shifted (+0.0427,+0.0409) px and
        // sit 0.0012 outside BOTH diagonals (see the numeric test below).
        list.extend_from_slice(&[base + 1, base, base + 3, base + 1, base + 3, base + 2]);
    } else {
        list.extend_from_slice(&[base, base + 1, base + 2]);
    }
}

fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len < 1e-6 {
        [0.0, 1.0, 0.0]
    } else {
        [n[0] / len, n[1] / len, n[2] / len]
    }
}

/// Dominant-axis planar projection (the inverse of what the original engine
/// effectively does; exact mapping still needs the D3D draw path).
/// Average normals of up-facing terrain vertices that share a position so
/// grass banks shade smoothly instead of showing per-polygon facets.
fn smooth_terrain_normals(mesh: &mut TrackMesh) {
    use std::collections::HashMap;
    let mut sums: HashMap<(i32, i32, i32), [f32; 3]> = HashMap::new();

    let key_of = |p: [f32; 3]| {
        (
            (p[0] * 8.0).round() as i32,
            (p[1] * 8.0).round() as i32,
            (p[2] * 8.0).round() as i32,
        )
    };
    for v in &mesh.vertices {
        if v.normal[1] < 0.55 || !v.smooth_shading {
            continue;
        }
        let s = sums.entry(key_of(v.position)).or_insert([0.0; 3]);
        for (slot, n) in s.iter_mut().zip(v.normal.iter()) {
            *slot += *n;
        }
    }
    // Soften baked shading within a position cluster, but only between
    // vertices whose colours are already close (avoids mixing grass and dirt).
    {
        let mut groups: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (i, v) in mesh.vertices.iter().enumerate() {
            if v.normal[1] < 0.55 || !v.smooth_shading {
                continue;
            }
            groups.entry(key_of(v.position)).or_default().push(i);
        }
        let channel = |c: u32, sh: u32| ((c >> sh) & 0xFF) as i32;
        for idxs in groups.values() {
            if idxs.len() < 2 {
                continue;
            }
            let mut out = Vec::with_capacity(idxs.len());
            for &i in idxs {
                let c = mesh.vertices[i].color;
                let (r, g, b) = (channel(c, 16), channel(c, 8), channel(c, 0));
                let mut acc = [0i32; 3];
                let mut n = 0i32;
                for &j in idxs {
                    let d = mesh.vertices[j].color;
                    let (r2, g2, b2) = (channel(d, 16), channel(d, 8), channel(d, 0));
                    if (r - r2).abs() <= 36 && (g - g2).abs() <= 36 && (b - b2).abs() <= 36 {
                        acc[0] += r2;
                        acc[1] += g2;
                        acc[2] += b2;
                        n += 1;
                    }
                }
                let avg = if n > 0 {
                    [
                        (acc[0] / n) as u32,
                        (acc[1] / n) as u32,
                        (acc[2] / n) as u32,
                    ]
                } else {
                    [r as u32, g as u32, b as u32]
                };
                out.push((i, 0xFF00_0000 | (avg[0] << 16) | (avg[1] << 8) | avg[2]));
            }
            for (i, c) in out {
                mesh.vertices[i].color = c;
            }
        }
    }
    for v in &mut mesh.vertices {
        if v.normal[1] < 0.55 || !v.smooth_shading {
            continue;
        }
        let key = key_of(v.position);
        if let Some(s) = sums.get(&key) {
            let len = (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt();
            if len > 0.001 {
                v.normal = [s[0] / len, s[1] / len, s[2] / len];
            }
        }
    }
}

fn planar_uv(p: [f32; 3], n: [f32; 3]) -> [f32; 2] {
    // Production scale is UV_WORLD_SCALE; NFS4_UV_SCALE overrides it for tuning.
    static SCALE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    let world = *SCALE.get_or_init(|| {
        std::env::var("NFS4_UV_SCALE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .filter(|v| *v > 0.1)
            .unwrap_or(UV_WORLD_SCALE)
    });
    let s = 1.0 / world;
    let mut nn = [n[0], n[1], n[2]];
    let len = (nn[0] * nn[0] + nn[1] * nn[1] + nn[2] * nn[2]).sqrt();
    if len > 1e-6 {
        for v in &mut nn {
            *v /= len;
        }
    }
    if nn[1].abs() >= 0.85 {
        // Horizontal surfaces: project on XZ.
        return [p[0] * s, p[2] * s];
    }
    // Walls: tangent = Y x n (horizontal), bitangent = n x tangent, with the
    // bitangent forced upwards so window rows stay upright.
    let t = [-nn[2], 0.0, nn[0]];
    let tl = (t[0] * t[0] + t[2] * t[2]).sqrt().max(1e-6);
    let t = [t[0] / tl, 0.0, t[2] / tl];
    let mut b = [
        nn[1] * t[2] - nn[2] * t[1],
        nn[2] * t[0] - nn[0] * t[2],
        nn[0] * t[1] - nn[1] * t[0],
    ];
    let bl = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt().max(1e-6);
    for v in &mut b {
        *v /= bl;
    }
    let flip = if b[1] < 0.0 { -1.0 } else { 1.0 };
    let u = (p[0] * t[0] + p[1] * t[1] + p[2] * t[2]) * s;
    let v = (p[0] * b[0] + p[1] * b[1] + p[2] * b[2]) * s * flip;
    [u, v]
}

/// Round 321: FRD static polygon UVs are local quad tables selected by
/// `poly.texflags` bits 2..4 (`texflags & 0x1C`), not a world planar
/// projection.  Derived by matching 8097 non-degenerate journal scene
/// triangles to their TR.FRD polygon vertex `n` and journal UV (all 8097
/// exact; 0 bad).  The table for n=0..3 of each flag nibble:
///   0x00 -> [(1,0),(0,0),(0,1),(1,1)]   (U: u mirrored)
///   0x04 -> [(1,1),(1,0),(0,0),(0,1)]   (90-degree rotation)
///   0x0C -> [(0,0),(0,1),(1,1),(1,0)]   (U/V swapped)
///   0x10 -> [(0,0),(1,0),(1,1),(0,1)]   (identity; TRE 0x8010, GRB1 16...)
///   0x14 -> [(0,1),(0,0),(1,0),(1,1)]   (V flip of 0x0C; OVR4 20/212)
///   0x1C -> [(1,0),(1,1),(0,1),(0,0)]   (SN05 28/220)
/// The OVR4 (0x0C/0x14) and TRE (0x10/0x00) tables implemented above are the
/// same family and remain in their dedicated branches.  Including bit5
/// (texflags & 0x3C, all values from all matched journal triangles):
///   0x08 -> [(0,1),(1,1),(1,0),(0,0)]   (RN24 8, SHDM 8)
///   0x20 -> [(1,1),(0,1),(0,0),(1,0)]   (SHDK 32/160, RN24 32, SHDJ 288)
///   0x30 -> [(0,1),(1,1),(1,0),(0,0)]   (SHDJ 48; same as 0x08)
/// Other bit patterns (0x18/0x24/0x28/0x2C/0x34/0x38/0x3C) were not observed
/// in matched journal triangles; return None and keep the previous path.
pub fn frd_static_local_uv(texflags: u16, n: usize) -> Option<[f32; 2]> {
    let table: [[f32; 2]; 4] = match texflags & 0x3C {
        0x00 => [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
        0x04 => [[1.0, 1.0], [1.0, 0.0], [0.0, 0.0], [0.0, 1.0]],
        0x08 => [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        0x0C => [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
        0x10 => [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
        0x14 => [[0.0, 1.0], [0.0, 0.0], [1.0, 0.0], [1.0, 1.0]],
        0x1C => [[1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]],
        0x20 => [[1.0, 1.0], [0.0, 1.0], [0.0, 0.0], [1.0, 0.0]],
        0x30 => [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        _ => return None,
    };
    Some(table[n & 3])
}

#[cfg(test)]
mod frd_road_geom_tests {
    use super::{is_hills_pairfinal_roads, RoadSample};

    fn road(n: usize, first: [f32; 3]) -> Vec<RoadSample> {
        let mut v = vec![([0.0f32; 3], [0.0f32; 3], [0.0f32; 3], 1.0f32, 1.0f32); n];
        if n > 0 {
            v[0].0 = first;
        }
        v
    }

    #[test]
    fn hills_pairfinal_vroad_scope_matches_the_engine_predicate() {
        let hills = road(1087, [-0.90188599, -0.0498, 1.9045563]);
        assert!(is_hills_pairfinal_roads(&hills));
        assert!(!is_hills_pairfinal_roads(&road(
            1086,
            [-0.90188599, -0.0498, 1.9045563]
        )));
        assert!(!is_hills_pairfinal_roads(&road(1087, [0.0, 0.0, 0.0])));
        assert!(!is_hills_pairfinal_roads(&[]));
    }
}

#[cfg(test)]
mod static_uv_tests {
    use super::frd_static_local_uv;

    #[test]
    fn texflags_nibble_selects_local_uv_table() {
        assert_eq!(frd_static_local_uv(0, 0), Some([1.0, 0.0]));
        assert_eq!(frd_static_local_uv(256, 2), Some([0.0, 1.0]));
        assert_eq!(frd_static_local_uv(16, 1), Some([1.0, 0.0]));
        assert_eq!(frd_static_local_uv(32784, 0), Some([0.0, 0.0])); // TRE 0x8010
        assert_eq!(frd_static_local_uv(4, 0), Some([1.0, 1.0]));
        assert_eq!(frd_static_local_uv(32772, 1), Some([1.0, 0.0]));
        assert_eq!(frd_static_local_uv(12, 2), Some([1.0, 1.0])); // OVR4 12
        assert_eq!(frd_static_local_uv(20, 0), Some([0.0, 1.0])); // OVR4 20
        assert_eq!(frd_static_local_uv(28, 3), Some([0.0, 0.0])); // SN05 28
        assert_eq!(frd_static_local_uv(32, 0), Some([1.0, 1.0])); // SHDK/SHDJ 0x20
        assert_eq!(frd_static_local_uv(8, 1), Some([1.0, 1.0])); // RN24/SHDM 0x08
        assert_eq!(frd_static_local_uv(48, 2), Some([1.0, 0.0])); // SHDJ 0x30
                                                                  // Not-observed bit patterns keep the old path.
        assert_eq!(frd_static_local_uv(24, 0), None);
    }

    #[test]
    fn strf_is_not_a_sign_card_and_uses_the_texflags_table() {
        use super::is_sign_card_texture;
        assert!(!is_sign_card_texture("STR1")); // Round 662: STR1 uses texflags 0x10
        assert!(is_sign_card_texture("STR2"));
        assert!(is_sign_card_texture("STR3"));
        assert!(!is_sign_card_texture("STRF"));
        // HILLS STRF texflags 0 -> the generic table; with the repeated-index
        // rule the retail UVs are (1,0) (0,0) (0,1) (1,1) for n=0..3.
        assert_eq!(frd_static_local_uv(0, 0), Some([1.0, 0.0]));
        assert_eq!(frd_static_local_uv(0, 1), Some([0.0, 0.0]));
        assert_eq!(frd_static_local_uv(0, 2), Some([0.0, 1.0]));
        assert_eq!(frd_static_local_uv(0, 3), Some([1.0, 1.0]));
    }

    #[test]
    fn str1_is_not_a_sign_card_and_uses_the_texflags_table() {
        use super::is_sign_card_texture;
        assert!(!is_sign_card_texture("STR1"));
        assert!(!is_sign_card_texture("str1"));
        assert!(is_sign_card_texture("STR2"));
        // HILLS TR.FRD block3 obj chunk0 kind4 poly1 (raw tex129, texflags
        // 0x10): journal draw1600 at 4K has slot order (v1,v0,v3,v2) with UV
        // (1,0)(0,0)(0,1)(1,1); by slot that is the 0x10 table below.
        assert_eq!(frd_static_local_uv(0x10, 0), Some([0.0, 0.0]));
        assert_eq!(frd_static_local_uv(0x10, 1), Some([1.0, 0.0]));
        assert_eq!(frd_static_local_uv(0x10, 2), Some([1.0, 1.0]));
        assert_eq!(frd_static_local_uv(0x10, 3), Some([0.0, 1.0]));
    }

    #[test]
    fn strf_vertices_are_excluded_from_position_shade_smoothing() {
        use super::{smooth_terrain_normals, TrackMesh, TrackVertex};
        let mk = |color: u32, smooth_shading: bool| TrackVertex {
            position: [0.0, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            uv: [0.0, 0.0],
            color,
            decal: false,
            unlit: false,
            smooth_shading,
            billboard: None,
            retail_object_local: None,
            retail_object_origin: None,
        };
        // One STRF-like (unsmoothed) vertex next to two terrain vertices at the
        // same quantised position: the STRF colour must stay the baked
        // 0xff4b508c, while the two terrain colours average to 0xff464b87.
        let mut mesh = TrackMesh {
            vertices: vec![
                mk(0xff4b508c, false),
                mk(0xff4b508c, true),
                mk(0xff414683, true),
            ],
            ..Default::default()
        };
        smooth_terrain_normals(&mut mesh);
        assert_eq!(mesh.vertices[0].color, 0xff4b508c);
        assert_eq!(mesh.vertices[1].color, 0xff464b87);
        assert_eq!(mesh.vertices[2].color, 0xff464b87);
    }
}

#[cfg(test)]
mod fog_region_tests {
    use super::parse_env;

    #[test]
    fn parses_tr_ini_fog_regions() {
        let text = "[fog]\nfogColor=[150,150,200]\nfogDensity=30\nfogNumRegions=2\n\
[fog region 0]\nstartSlice=850\ns_color=[150,150,200]\ns_density=30\n\
centerSlice=910\nc_color=[150,150,200]\nc_density=90\nendSlice=1000\n\
e_color=[150,150,200]\ne_density=30\n\
[fog region 1]\nstartSlice=1000\nendSlice=1086\n";
        let env = parse_env(text);
        assert_eq!(env.fog_regions.len(), 2);
        assert_eq!(env.fog_regions[0].start_slice, 850.0);
        assert_eq!(env.fog_regions[0].center_density, 90.0);
        assert_eq!(env.fog_regions[1].end_slice, 1086.0);
    }
}

#[cfg(test)]
mod trf_billboard_tests {
    use super::*;

    fn trf_object(raw_tex: u16) -> frd::Object {
        frd::Object {
            kind: 2,
            index: 0,
            position: [26.660114, 7.908004, 56.509377],
            vertices: vec![
                [3.4217, 0.0, 0.6442],
                [-3.4217, 0.0, -0.6442],
                [3.4217, 10.06, 0.6442],
                [-3.4217, 10.06, -0.6442],
            ],
            shading: vec![0xff424885, 0xff424885, 0xff414683, 0xff424885],
            polygons: vec![Polygon {
                v: [3, 2, 0, 1],
                texture: raw_tex,
                texflags: 0x8000,
                animflags: 0,
                chunk: 0,
            }],
            object_chunk: 2,
        }
    }

    fn names() -> Vec<String> {
        let mut v = vec![String::new(); 146];
        v[144] = "TRF1".into();
        v[145] = "TRF2".into();
        v
    }

    #[test]
    fn chunk2_static_quad_maps_to_trf_billboard_with_baked_yaw() {
        let mut mesh = TrackMesh::default();
        let mut batches = Vec::new();
        assert!(emit_trf_object_billboard(
            &mut mesh,
            &mut batches,
            &trf_object(140),
            &names()
        ));
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(batches.len(), 1);
        let b = &batches[0];
        assert_eq!(b.texture, 144, "raw 140 must dereference to FSH144 TRF1");
        assert!(b.alpha_test && b.object_billboard);
        assert_eq!(b.indices, vec![0, 1, 2, 0, 2, 3]);
        let bb = mesh.vertices[2].billboard.unwrap();
        assert!((bb.half_w - 3.4819).abs() < 1e-3);
        assert!((bb.half_h - 5.03).abs() < 1e-5);
        assert!((bb.yaw - 10.66f32.to_radians()).abs() < 1e-4);
        assert!((bb.center[1] - 12.938).abs() < 1e-3);
        // Round 590: vertices are pushed in journal vertex order v0..v3; each
        // vertex's billboard corner is the involution CORNER_TO_JOURNAL[j]
        // ([2,3,0,1]).  Journal UV table stays (0,0),(1,0),(1,1),(0,1).
        assert_eq!(mesh.vertices[0].uv, [0.0, 0.0]);
        assert_eq!(mesh.vertices[1].uv, [1.0, 0.0]);
        assert_eq!(mesh.vertices[2].uv, [1.0, 1.0]);
        assert_eq!(mesh.vertices[3].uv, [0.0, 1.0]);
        assert_eq!(mesh.vertices[0].billboard.unwrap().corner, 2);
        assert_eq!(mesh.vertices[1].billboard.unwrap().corner, 3);
        assert_eq!(mesh.vertices[2].billboard.unwrap().corner, 0);
        assert_eq!(mesh.vertices[3].billboard.unwrap().corner, 1);
        // Round 319: journal TRF colour at this corner is the reversed
        // obj.shading order; corner3/uv[1,0] now carries 0xff414683.
        assert_eq!(mesh.vertices[2].color, 0xff424885);
        assert_eq!(mesh.vertices[0].color, 0xff424885);
        assert_eq!(mesh.vertices[1].color, 0xff414683);

        let mut mesh2 = TrackMesh::default();
        let mut batches2 = Vec::new();
        assert!(emit_trf_object_billboard(
            &mut mesh2,
            &mut batches2,
            &trf_object(141),
            &names()
        ));
        assert_eq!(batches2[0].texture, 145);

        let mut mesh3 = TrackMesh::default();
        let mut batches3 = Vec::new();
        assert!(!emit_trf_object_billboard(
            &mut mesh3,
            &mut batches3,
            &trf_object(142),
            &names()
        ));
        assert!(mesh3.vertices.is_empty() && batches3.is_empty());
    }
}

#[cfg(test)]
mod lmp_billboard_tests {
    use super::*;

    fn lamp_object() -> frd::Object {
        frd::Object {
            kind: 2,
            index: 2,
            position: [63.68121337890625, 1.0552992820739746, -21.655569076538086],
            vertices: vec![
                [0.5603542327880859, 0.0, 0.11809539794921875],
                [-0.5603542327880859, 0.0, -0.11809539794921875],
                [0.5603542327880859, 5.723629474639893, 0.11809539794921875],
                [-0.5603542327880859, 5.723629474639893, -0.11809539794921875],
                [-0.5603542327880859, 7.08773946762085, -0.11809539794921875],
                [0.5603542327880859, 7.08773946762085, 0.11809539794921875],
            ],
            shading: vec![0xFFFF_FFFF; 6],
            polygons: vec![
                Polygon {
                    v: [3, 2, 0, 1],
                    texture: 70,
                    texflags: 0x8000,
                    animflags: 0,
                    chunk: 0,
                },
                Polygon {
                    v: [4, 5, 2, 3],
                    texture: 71,
                    texflags: 0x8000,
                    animflags: 0,
                    chunk: 0,
                },
            ],
            object_chunk: 2,
        }
    }

    fn names() -> Vec<String> {
        let mut v = vec![String::new(); 72];
        v[70] = "LMP1".into();
        v[71] = "LMP4".into();
        v
    }

    #[test]
    fn lamp_chunk2_quads_are_billboards_with_baked_local_yaw() {
        let mut mesh = TrackMesh::default();
        let mut batches = Vec::new();
        assert!(emit_lmp_object_billboard(
            &mut mesh,
            &mut batches,
            &lamp_object(),
            &names()
        ));
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].texture, 70);
        assert_eq!(batches[1].texture, 71);
        assert!(batches.iter().all(|b| b.alpha_test && b.object_billboard));
        assert_eq!(batches[0].indices, vec![0, 1, 2, 0, 2, 3]);
        assert_eq!(batches[1].indices, vec![4, 5, 6, 4, 6, 7]);
        let bb = mesh.vertices[0].billboard.unwrap();
        // local v0 = (0.560354, 0, 0.118095) -> atan2 = 11.9005 deg
        assert!(
            (bb.yaw.to_degrees() - 11.9005).abs() < 1e-3,
            "yaw {}",
            bb.yaw.to_degrees()
        );
        assert!((bb.half_w - 0.57266342).abs() < 1e-6);
        assert!((bb.half_h - 2.86181474).abs() < 1e-5);
        let bb4 = mesh.vertices[4].billboard.unwrap();
        assert!((bb4.half_h - 0.68205500).abs() < 1e-5);
        assert!((bb4.center[1] - 7.46098375).abs() < 1e-4);
        assert!((bb.center[1] - 3.91711402).abs() < 1e-4);
        // Round735: vertices are pushed in retail's record order j=0..3
        // (uv 00,10,11,01); corner = CORNER_TO_JOURNAL[j] = [2,3,0,1].
        assert_eq!(mesh.vertices[0].billboard.unwrap().corner, 2);
        assert_eq!(mesh.vertices[0].uv, [0.0, 0.0]);
        assert_eq!(mesh.vertices[1].billboard.unwrap().corner, 3);
        assert_eq!(mesh.vertices[1].uv, [1.0, 0.0]);
        assert_eq!(mesh.vertices[2].billboard.unwrap().corner, 0);
        assert_eq!(mesh.vertices[2].uv, [1.0, 1.0]);
        assert_eq!(mesh.vertices[3].billboard.unwrap().corner, 1);
        assert_eq!(mesh.vertices[3].uv, [0.0, 1.0]);
        let mut bad = lamp_object();
        bad.polygons[0].texture = 69;
        let (mut m2, mut b2) = (TrackMesh::default(), Vec::new());
        assert!(!emit_lmp_object_billboard(&mut m2, &mut b2, &bad, &names()));
        assert!(m2.vertices.is_empty() && b2.is_empty());
    }

    #[test]
    fn lamp_billboard_corners_reproduce_journal_world_vertices() {
        // Journal draw 1617 (LMP1 at block1 object2): world vertices
        // back-projected from the exact NFS4JSTR screen x,y,rhw f32 values
        // through the memory camera (other_lmp_billboard.log / camera_recon).
        let journal = [
            [63.4865, 6.774, -22.1927],
            [63.8595, 6.774, -21.1099],
            [63.8595, 1.0506, -21.1099],
            [63.4866, 1.0506, -22.1927],
        ];
        let camera = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
        let mut mesh = TrackMesh::default();
        let mut batches = Vec::new();
        assert!(emit_lmp_object_billboard(
            &mut mesh,
            &mut batches,
            &lamp_object(),
            &names()
        ));
        // Same math as scene.rs Billboard::position: dir = center-camera
        // horizontal, right = Y x dir, axis = right cos(yaw) + dir sin(yaw).
        for v in &mesh.vertices[..4] {
            let bb = v.billboard.unwrap();
            let mut dir = [bb.center[0] - camera[0], 0.0, bb.center[2] - camera[2]];
            let l = (dir[0] * dir[0] + dir[2] * dir[2]).sqrt();
            dir[0] /= l;
            dir[2] /= l;
            let right = [dir[2], 0.0, -dir[0]];
            let axis = [
                right[0] * bb.yaw.cos() + dir[0] * bb.yaw.sin(),
                0.0,
                right[2] * bb.yaw.cos() + dir[2] * bb.yaw.sin(),
            ];
            let sx = if bb.corner == 0 || bb.corner == 3 {
                -1.0
            } else {
                1.0
            };
            let sy = if bb.corner < 2 { -1.0 } else { 1.0 };
            let p = [
                bb.center[0] + axis[0] * bb.half_w * sx,
                bb.center[1] + bb.half_h * sy,
                bb.center[2] + axis[2] * bb.half_w * sx,
            ];
            let j = match bb.corner {
                0 => 2,
                1 => 3,
                2 => 0,
                _ => 1,
            };
            let d = ((p[0] - journal[j][0]).powi(2)
                + (p[1] - journal[j][1]).powi(2)
                + (p[2] - journal[j][2]).powi(2))
            .sqrt();
            assert!(d < 0.02, "corner {} journal {} off by {d}", bb.corner, j);
        }
    }
}

#[cfg(test)]
mod flg_anim_tests {
    use super::*;

    #[test]
    fn flg1_animflags43_animation_formula_matches_both_captures() {
        // Round 703: the frame is (tick / (animflags>>3)) % (animflags&7);
        // content = raw + frame.  animflags 43 -> step 5, count 3.
        assert_eq!(polygon_content_index(59), 59); // frame 0 = FLG1
        let a = TextureAnim {
            raw: 59,
            step: 5,
            count: 3,
        };
        assert_eq!(a.frame(451), 0); // same_tick oracle: image 1036 = FLG1
        assert_eq!(a.content_at(451), 59);
        // Frame 1 / 2 occur for the tick windows [5,10) and [10,15) mod 15.
        assert_eq!(a.frame(455), 1);
        assert_eq!(a.content_at(455), 60); // FLG2
        assert_eq!(a.frame(460), 2);
        assert_eq!(a.content_at(460), 61); // FLG3
        assert_eq!(a.frame(465), 0);
        assert_eq!(a.content_at(554), 61); // 110 % 3 = 2
        assert_eq!(a.content_at(555), 59); // 111 % 3 = 0
                                           // Standard skip-list mappings are untouched (no animation frame).
        assert_eq!(polygon_content_index(134), 138); // TRB1
        assert_eq!(polygon_content_index(135), 139); // TRB2
        assert_eq!(polygon_content_index(136), 140); // TRB3
        assert_eq!(polygon_content_index(137), 141); // TRB4
    }
}

#[cfg(test)]
mod retail_quad_triangulation_tests {
    use super::*;

    fn emit_quad(poly: Polygon, vertices: &[[f32; 3]], names: &[String]) -> Vec<u32> {
        let mut mesh = TrackMesh::default();
        let mut buckets: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let mut anims: BTreeMap<u32, TextureAnim> = BTreeMap::new();
        let shading = vec![0xFFFF_FFFFu32; vertices.len()];
        emit_polygon(
            &mut mesh,
            &mut buckets,
            &mut anims,
            &poly,
            poly.chunk,
            vertices,
            &shading,
            [0.0; 3],
            None,
            names,
            &[],
            &[],
        );
        assert_eq!(mesh.vertices.len(), 4);
        let mut out = Vec::new();
        for v in buckets.values() {
            out.extend_from_slice(v);
        }
        out
    }

    fn point_in_tri(p: (f64, f64), a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> bool {
        let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
        };
        let d1 = cross(a, b, p);
        let d2 = cross(b, c, p);
        let d3 = cross(c, a, p);
        let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
        let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
        !(neg && pos)
    }

    #[test]
    fn hills_quad_triangulation_uses_retail_v1_v3_diagonal() {
        // HILLS TR.FRD block135 chunk9 poly0: v=[47,46,42,43], raw texture 87
        // -> FSH88 RN03. Its four world vertices, in FRD order.
        let verts = [
            [35.688, 27.436, 58.346],
            [34.746, 27.436, 59.901],
            [34.746, 24.094, 59.901],
            [35.688, 24.094, 58.346],
        ];
        let mut names = vec![String::new(); 89];
        names[88] = "RN03".to_string();
        let poly = Polygon {
            v: [0, 1, 2, 3],
            texture: 87,
            texflags: 0x8004,
            animflags: 0,
            chunk: 9,
        };
        let idx = emit_quad(poly, &verts, &names);
        assert_eq!(idx, vec![1, 0, 3, 1, 3, 2]);
        // v1-v3 diagonal, not the old v0-v2 fan: every old-fan triangle is
        // replaced by the retail fan from v1.
        let tri = |a: u32, b: u32, c: u32| [idx[a as usize], idx[b as usize], idx[c as usize]];
        assert_eq!(tri(0, 1, 2), [1, 0, 3]);
        assert_eq!(tri(3, 4, 5), [1, 3, 2]);
    }

    #[test]
    fn retail_diagonal_covers_rn03_dense_probe_point_with_journal_vertices() {
        // Screen vertices of journal draw 1374 (FRD v0..v3 = 47,46,42,43),
        // exact NFS4JSTR f32 values. Point = 240x136 interior grid
        // (x=952, y=563.823529) where the journal has 2 RN03 hits.
        let v0 = (950.39801_f64, 544.174683);
        let v1 = (921.845215_f64, 538.917114);
        let v2 = (926.386169_f64, 592.862244);
        let v3 = (954.731567_f64, 597.146057);
        let p = (952.0_f64, 563.8235294117648);
        // Retail order (v1,v0,v3)+(v1,v3,v2): the point is inside the first
        // triangle (barycentric margin ~1.9e-4) and not in the second.
        assert!(point_in_tri(p, v1, v0, v3));
        assert!(!point_in_tri(p, v1, v3, v2));
        // Engine-projected vertices of the same quad (Round-311 base clipped
        // TSV lines 2597/2598, RN03 batch353) are shifted by only
        // (+0.0427,+0.0409) px. With those, BOTH triangulations miss p:
        // old fan (v0,v1,v2)/(v0,v2,v3) and retail (v1,v0,v3).
        let e0 = (950.355713_f64, 544.133911);
        let e1 = (921.801819_f64, 538.876404);
        let e2 = (926.342834_f64, 592.820923);
        let e3 = (954.68927_f64, 597.104675);
        assert!(!point_in_tri(p, e0, e1, e2));
        assert!(!point_in_tri(p, e0, e2, e3));
        assert!(!point_in_tri(p, e1, e0, e3));
        assert!(!point_in_tri(p, e1, e3, e2));
    }
}

#[cfg(test)]
mod static_frd_quad_debug_tests {
    use super::*;

    fn object() -> frd::Object {
        frd::Object {
            kind: 4,
            index: 7,
            position: [1.5, -2.25, 3.0],
            vertices: vec![[0.0; 3]; 5],
            shading: vec![0xFFFF_FFFF; 5],
            polygons: Vec::new(),
            object_chunk: 3,
        }
    }

    fn object_poly() -> Polygon {
        Polygon {
            v: [0, 1, 2, 0],
            texture: 123,
            texflags: 0x8000,
            animflags: 0,
            chunk: 7,
        }
    }

    #[test]
    fn ordinary_quads_keep_neutral_object_defaults_and_raw_texture() {
        let poly = Polygon {
            v: [0, 1, 2, 3],
            texture: 0x0800 | 123,
            texflags: 0x8004,
            animflags: 43,
            chunk: 9,
        };
        let q = StaticFrdQuadDebug::ordinary(12, 34, &poly, 100);
        assert!(!q.object_origin);
        assert_eq!(q.block_idx, 12);
        assert_eq!(q.polygon_idx, 34);
        assert_eq!(q.chunk, 9);
        assert_eq!(q.texflags, 0x8004);
        assert_eq!(q.animflags, 43);
        assert_eq!(q.vertex_base, 100);
        assert_eq!(q.object_idx, None);
        assert_eq!(q.object_position, [0.0; 3]);
        assert_eq!(q.object_kind, 0);
        assert_eq!(q.object_chunk, None);
        assert!(!q.object_global);
        assert_eq!(q.object_record_index, 0);
        assert_eq!(q.object_vertex_count, 0);
        assert_eq!(q.object_polygon_count, 0);
        // Texture fields describe the polygon for ordinary quads too; the
        // raw u16 keeps the lane bit (0x0800) that texture_index() masks off.
        assert_eq!(q.raw_texture_index, 123);
        assert_eq!(q.poly_texture_raw, 0x0800 | 123);
    }

    #[test]
    fn object_quads_carry_instance_provenance_for_block_and_global() {
        let mut obj = object();
        obj.polygons.push(object_poly());
        let poly = obj.polygons[0];
        let q = StaticFrdQuadDebug::object(45, 3, false, &obj, 2, &poly, 128);
        assert!(q.object_origin);
        assert_eq!(q.block_idx, 45);
        assert_eq!(q.object_idx, Some(3));
        assert!(!q.object_global);
        assert_eq!(q.object_position, [1.5, -2.25, 3.0]);
        assert_eq!(q.object_kind, 4);
        assert_eq!(q.object_chunk, Some(3));
        assert_eq!(q.object_record_index, 7);
        assert_eq!(q.object_vertex_count, 5);
        assert_eq!(q.object_polygon_count, 1);
        assert_eq!(q.raw_texture_index, 123);
        assert_eq!(q.poly_texture_raw, 123);
        assert_eq!(q.polygon_idx, 2);
        assert_eq!(q.chunk, 7);
        assert_eq!(q.texflags, 0x8000);
        assert_eq!(q.animflags, 0);
        assert_eq!(q.vertex_base, 128);

        // Global object quads: object_idx is the global array index and
        // object_global distinguishes it from block.objects even though the
        // legacy block_idx column carries the same number.
        let g = StaticFrdQuadDebug::object(19, 19, true, &obj, 2, &poly, 128);
        assert!(g.object_global);
        assert_eq!(g.object_idx, Some(19));
        assert_eq!(g.block_idx, 19);
        assert_eq!(g.object_chunk, Some(3));
    }

    #[test]
    fn serialized_metadata_contains_round590_fields() {
        let mut obj = object();
        obj.polygons.push(object_poly());
        let poly = obj.polygons[0];
        let q = StaticFrdQuadDebug::object(45, 3, false, &obj, 2, &poly, 128);
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(v["object_origin"], true);
        assert_eq!(v["object_idx"], 3);
        assert_eq!(v["object_kind"], 4);
        assert_eq!(v["object_chunk"], 3);
        assert_eq!(v["object_global"], false);
        assert_eq!(v["object_record_index"], 7);
        assert_eq!(v["object_vertex_count"], 5);
        assert_eq!(v["object_polygon_count"], 1);
        assert_eq!(v["raw_texture_index"], 123);
        assert_eq!(v["poly_texture_raw"], 123);
        assert_eq!(v["object_position"], serde_json::json!([1.5, -2.25, 3.0]));
        // Sidecar consumers deserialize the same JSON back into the struct.
        let back: StaticFrdQuadDebug = serde_json::from_value(v).unwrap();
        assert_eq!(back.object_idx, Some(3));
        assert_eq!(back.object_position, [1.5, -2.25, 3.0]);
        assert_eq!(back.object_vertex_count, 5);
        assert_eq!(back.raw_texture_index, 123);

        let ordinary = StaticFrdQuadDebug::ordinary(45, 2, &poly, 128);
        let ov = serde_json::to_value(&ordinary).unwrap();
        assert_eq!(ov["object_origin"], false);
        assert!(ov["object_idx"].is_null());
        assert!(ov["object_chunk"].is_null());
        assert_eq!(ov["object_position"], serde_json::json!([0.0, 0.0, 0.0]));
        assert_eq!(ov["object_vertex_count"], 0);
        assert_eq!(ov["raw_texture_index"], 123);
    }
}
