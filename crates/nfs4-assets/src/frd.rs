//! `TR.FRD` track geometry parser.
//!
//! NFS4 has no `.TRK`/`.COL` files: the whole track (road mesh, props, AI
//! virtual road, lights, sounds) is serialised into one little-endian POD dump.
//! Layout verified against 29/29 shipped files by consuming the file to the
//! exact EOF (see `docs/ASSET_FORMATS.md` §3).
//!
//! ```text
//! 0x00  header[28]
//! 0x1c  u32 nBlocksMinus1     ((numVRoad + 7) / 8) == nBlocks
//! 0x20  u32 numVRoad
//! 0x24  VRoadBlock[numVRoad]          84 B
//!       TrkBlockHeader[nBlocks]       1512 B
//!       TrkBlock[nBlocks]             vertices, shading, polygons, objects
//!       XObjChunk x2 (global)         u32 count + objects
//! ```

use crate::AssetError;

pub const VROAD_BLOCK_SIZE: usize = 84;
pub const TRACK_BLOCK_HEADER_SIZE: usize = 1512;
pub const POLYGON_SIZE: usize = 13;
pub const XOBJ_HEADER_SIZE: usize = 52;

/// FSH directory entries with `misc[0] == 64` and the `"d>"` text attachment.
/// The retail FRD texture field skips these four entries when addressing the
/// loaded TR0 FSH content (Round-309 journal/FRD numeric audit).
pub const FRD_TEXTURE_SKIPS: [u32; 4] = [77, 127, 128, 131];

/// Resolve the 11-bit FRD polygon texture field to the loaded FSH content index:
/// the general rule is `raw + count(skip <= raw)` for the four skipped content
/// entries, with the journal-verified sign-pair shifts at raw 126..=130.
pub fn frd_texture_to_content_index(raw: u32) -> u32 {
    // Round 327/328 journal/FRD numeric exception: raw 126/127 are the
    // front/back sign pair at the SSMX/SSBK geometry.  At screen 2013 that is
    // raw126 -> journal draw 1633 SSBK (FSH129); at screen 1902 raw127 ->
    // journal draw 1626 SSMX (FSH130).  The general skip formula gave
    // 126->127 (SS50, a `d>` duplicate with 0 journal draws), 127->129; the
    // pair needs 126->129, 127->130 (it inserts the skipped 127/128 slots one
    // raw earlier).  Verified by exact screen vertices/winding at journal
    // 1626/1633.
    if raw == 126 {
        return 129;
    }
    if raw == 127 {
        return 130;
    }
    // Round 371: the next pair has the same bug, compounded by the skipped
    // FSH131 (`d>` duplicate).  Journal draw 1600 (four vertices/two triangles
    // at x1912.11..1923.08, y853.20..863.17) is slot174 = FSH133 STR1.
    // variants_draw_matches maps its coincident front/back FRD polygons to raw
    // fields 128/129 (HILLS block3 chunk12 poly0/1).  The positive-area twin
    // (raw129) is engine batch `tr:132 STBK`, geometrically exact to draw1600,
    // but STBK is FSH132.  Counting only `skip <= raw` yields 131 for raw128;
    // FSH131 is itself skipped, and the old sequence also sends raw130 to the
    // already-used FSH133.  Starting at raw128 all four skipped entries lie in
    // the output range, giving 128..131 -> 132..135 (STBK/STR1/STR2/STR3).
    if raw >= 128 {
        return raw + 4;
    }
    raw + FRD_TEXTURE_SKIPS
        .iter()
        .filter(|&&skip| skip <= raw)
        .count() as u32
}

/// One 84-byte `VRoadBlock` (virtual-road / AI spline sample).
///
/// Field names and offsets match `docs/memory_symbols.yaml` (`layouts.VRoad`,
/// Round 308/309). The first 56 bytes were already consumed by the parser;
/// the Round-309 tail (`+56..+84`) is now decoded as well. Confidence below is
/// from the decompiled readers plus the pairfinal/HILLS byte audit:
/// "VERIFIED" has direct formula/index-range evidence, "INFERRED" is a
/// provisional semantic name (the bytes/offsets are real, the meaning is not
/// fully proven).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct VRoad {
    pub ref_pt: [f32; 3],
    pub normal: [f32; 3],
    pub forward: [f32; 3],
    pub right: [f32; 3],
    pub left_wall: f32,
    pub right_wall: f32,
    /// VERIFIED (+56, f32): width of a lane on the left of the centre.
    /// sub_41CCE0 maps a lateral offset to a lane index with
    /// `(int)((a2 + 0.5*w) * (4/(int)(4*w))) + 6`; sub_418740/sub_418FE0 use
    /// `(lane-6.5)*w` for lane centres and `left_wall - left_lane_count*w`
    /// for the outer boundary.
    pub left_lane_width: f32,
    /// VERIFIED (+60, f32): width of a lane on the right of the centre.
    /// sub_41CCE0 right branch uses `(int)((a2 - 0.5*w) * (4/(int)(4*w))) + 7`;
    /// lane centres use `(lane-6.5)*w`, outer boundary
    /// `right_wall - right_lane_count*w`.
    pub right_lane_width: f32,
    /// INFERRED (+64, u32): packed pair of little-endian i16 mirror node
    /// links. Low i16 (+64) is `mirror_node_a` (sub_43B500 when camera copy
    /// field +0xC4 == 2); high i16 (+66) is `mirror_node_b` (when == 8).
    /// A negative value (-1) means "none". Every non-negative link across the
    /// 29 shipped TR*.FRD files is `< numVRoad` and satisfies
    /// `link[link[i]] == i`. The field name follows memory_symbols.yaml;
    /// use [`VRoad::mirror_node_a`] / [`VRoad::mirror_node_b`] for the i16s.
    pub mirror_nodes_packed: u32,
    /// VERIFIED (+68, u32): number of lanes left of the centre.
    /// Lane-index bounds are `[6-left_lane_count, 7+right_lane_count]`
    /// (sub_403C50/418F60/41A290/4041E0/404120), target clamp
    /// `[7-left_lane_count, 6+right_lane_count]` (sub_411B30).
    pub left_lane_count: u32,
    /// VERIFIED (+72, u32): number of lanes right of the centre.
    /// Same bound/clamp and centre/boundary formulas as `left_lane_count`.
    pub right_lane_count: u32,
    /// VERIFIED (+76, u32): allowed-lane bitmask; lane `i` (0..=13) is
    /// allowed iff bit `14 - i` is set (sub_41CC80/sub_41CC00 build
    /// `1 << (14-lane)`; sub_41DE40/sub_43E2A0 test for holes/non-contiguity).
    /// Some tracks store a sign-extended 16-bit mask in bits 16..31.
    pub lane_mask: u32,
    /// INFERRED (+80, u8): provisional "roof zone" id for the left side of
    /// the centre (sub_4399D0 when `dot(right, point-ref_pt) <= 0`). Only the
    /// value 2 is tested true: it selects the HEIGHTS.SIM height cap in
    /// sub_43B390 and the 0.5 factor in sub_417260/sub_448E60.
    pub left_roof_zone: u8,
    /// INFERRED (+81, u8): provisional "roof zone" id for the right side
    /// (`dot(right, point-ref_pt) > 0` branch of sub_4399D0); only == 2 is
    /// tested true.
    pub right_roof_zone: u8,
    /// INFERRED (+82, u8): per-node/per-side surface id used for lanes <= 7
    /// (sub_42E5A0); fed to sub_42E680's per-track byte table lookup.
    pub surface_id_a: u8,
    /// INFERRED (+83, u8): per-node/per-side surface id used for lanes > 7
    /// (track 12/16 special windows use > 5); same lookup as `surface_id_a`.
    pub surface_id_b: u8,
}

impl VRoad {
    /// Low i16 at +64 (`mirror_node_a`, inferred); -1 means no mirror.
    pub fn mirror_node_a(&self) -> i16 {
        self.mirror_nodes_packed as u16 as i16
    }

    /// High i16 at +66 (`mirror_node_b`, inferred); -1 means no mirror.
    pub fn mirror_node_b(&self) -> i16 {
        (self.mirror_nodes_packed >> 16) as u16 as i16
    }
}

// Keep the Rust layout identical to the on-disk 84-byte VRoadBlock and guard
// the offsets recorded in docs/memory_symbols.yaml (Round 309).
const _: () = {
    assert!(std::mem::size_of::<VRoad>() == VROAD_BLOCK_SIZE);
    assert!(std::mem::offset_of!(VRoad, left_lane_width) == 56);
    assert!(std::mem::offset_of!(VRoad, right_lane_width) == 60);
    assert!(std::mem::offset_of!(VRoad, mirror_nodes_packed) == 64);
    assert!(std::mem::offset_of!(VRoad, left_lane_count) == 68);
    assert!(std::mem::offset_of!(VRoad, right_lane_count) == 72);
    assert!(std::mem::offset_of!(VRoad, lane_mask) == 76);
    assert!(std::mem::offset_of!(VRoad, left_roof_zone) == 80);
    assert!(std::mem::offset_of!(VRoad, right_roof_zone) == 81);
    assert!(std::mem::offset_of!(VRoad, surface_id_a) == 82);
    assert!(std::mem::offset_of!(VRoad, surface_id_b) == 83);
};

#[derive(Debug, Clone, Copy, Default)]
pub struct Polygon {
    /// Vertex indices, relative to the owning block/object.
    pub v: [u16; 4],
    /// Low 11 bits index the track's FSH directory; bit 11 marks lane polys.
    pub texture: u16,
    pub texflags: u16,
    pub animflags: u8,
    /// Polygon chunk index 0..10 (material/LOD group).
    pub chunk: u8,
}

impl Polygon {
    pub fn texture_index(&self) -> u32 {
        (self.texture & 0x07FF) as u32
    }

    pub fn is_lane(&self) -> bool {
        self.texture & 0x0800 != 0
    }

    /// Triangulate this (possibly degenerate quad) polygon.
    pub fn triangles(&self) -> Vec<[u16; 3]> {
        let a = self.v;
        if a[3] == a[2] || a[3] == a[0] {
            vec![[a[0], a[1], a[2]]]
        } else {
            vec![[a[0], a[1], a[2]], [a[0], a[2], a[3]]]
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Object {
    pub kind: u32,
    pub index: u32,
    pub position: [f32; 3],
    pub vertices: Vec<[f32; 3]>,
    pub shading: Vec<u32>,
    pub polygons: Vec<Polygon>,
    /// XObjChunk index 0..4 this object was read from; `u8::MAX` for the two
    /// global object arrays. Retail billboards live in chunk 2.
    pub object_chunk: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Block {
    pub vertices: Vec<[f32; 3]>,
    pub shading: Vec<u32>,
    pub polygons: Vec<Polygon>,
    pub objects: Vec<Object>,
    pub centre: [f32; 3],
    pub pt_min: [f32; 3],
    pub pt_max: [f32; 3],
    /// Four bbox corners (`ptBounding`, block header +132, 12 floats): the
    /// input to `sub_435280`'s block frustum gate (`437770` passes
    /// `&block[33]` as its `a2`).  Round 654: HILLS header +132 is
    /// byte-identical to the Round 592 `R592_TICK559_BBOXES` dump fixture.
    pub pt_bounding: [[f32; 3]; 4],
    /// Valid entries of the 300-slot `nbdData` table at block header +180,
    /// in table order (`{ i16 block, i16 lod }`). `sub_437770` walks exactly
    /// this table when the block is the camera's current sector
    /// (`*(dword_655B94+0x10)`); an entry's `lod` is either an explicit LOD
    /// index into `unk_5AEF48` or `-1` to fall back to the distance LOD
    /// (`sub_433890`). Round 653: only the static loader copies this table
    /// (4327B0), so it is track data, not a runtime/capture-derived set.
    pub neighbours: Vec<BlockNeighbour>,
}

/// One valid `nbdData` entry (block header +180, 300 x 4 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockNeighbour {
    /// Block index `sub_437770` visits. Only non-negative entries are valid.
    pub block: u16,
    /// Explicit LOD index, or `-1` for the distance LOD (`sub_433890`).
    pub lod: i16,
}

#[derive(Debug, Clone)]
pub struct Track {
    pub vroad: Vec<VRoad>,
    pub blocks: Vec<Block>,
    pub global_objects: Vec<Object>,
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos }
    }

    fn need(&self, n: usize) -> Result<(), AssetError> {
        let end = self.pos.checked_add(n).ok_or(AssetError::Truncated)?;
        if end > self.data.len() {
            return Err(AssetError::Truncated);
        }
        Ok(())
    }

    fn u32(&mut self) -> Result<u32, AssetError> {
        self.need(4)?;
        let v = u32::from_le_bytes(self.data[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    fn u8(&mut self) -> Result<u8, AssetError> {
        self.need(1)?;
        let v = self.data[self.pos];
        self.pos += 1;
        Ok(v)
    }

    fn f32(&mut self) -> Result<f32, AssetError> {
        Ok(f32::from_bits(self.u32()?))
    }

    fn i16(&mut self) -> Result<i16, AssetError> {
        self.need(2)?;
        let v = i16::from_le_bytes(self.data[self.pos..self.pos + 2].try_into().unwrap());
        self.pos += 2;
        Ok(v)
    }

    #[allow(dead_code)]
    fn skip(&mut self, n: usize) -> Result<(), AssetError> {
        self.need(n)?;
        self.pos += n;
        Ok(())
    }

    fn vec3(&mut self) -> Result<[f32; 3], AssetError> {
        Ok([self.f32()?, self.f32()?, self.f32()?])
    }
}

#[derive(Debug, Clone, Default)]
struct Header {
    sz: [u32; 11],
    n_vertices: u32,
    n_xobj: u32,
    n_polyobj: u32,
    n_sounds: u32,
    n_lights: u32,
    nobj: [u32; 4],
    n_polygons: u32,
    centre: [f32; 3],
    pt_min: [f32; 3],
    pt_max: [f32; 3],
    pt_bounding: [[f32; 3]; 4],
    neighbours: Vec<BlockNeighbour>,
}

pub fn parse(data: &[u8]) -> Result<Track, AssetError> {
    if data.len() < 36 || data[0] != 0x58 || data[1] != 0x00 || data[2] != 0xEF || data[3] != 0xBE {
        return Err(AssetError::BadMagic("TR.FRD"));
    }
    let n_blocks = u32::from_le_bytes(data[28..32].try_into().unwrap())
        .checked_add(1)
        .ok_or(AssetError::BadValue("FRD block counts"))? as usize;
    let num_vroad = u32::from_le_bytes(data[32..36].try_into().unwrap()) as usize;
    if n_blocks == 0 || n_blocks > 4096 || num_vroad > 65536 {
        return Err(AssetError::BadValue("FRD block counts"));
    }
    if num_vroad.div_ceil(8) != n_blocks {
        log::warn!("FRD: ((numVRoad={num_vroad}+7)/8) != nBlocks={n_blocks}; continuing anyway");
    }

    let mut r = Reader::new(data, 36);
    let mut vroad = Vec::with_capacity(num_vroad);
    for _ in 0..num_vroad {
        let start = r.pos;
        let ref_pt = r.vec3()?;
        let normal = r.vec3()?;
        let forward = r.vec3()?;
        let right = r.vec3()?;
        let left_wall = r.f32()?;
        let right_wall = r.f32()?;
        let left_lane_width = r.f32()?;
        let right_lane_width = r.f32()?;
        let mirror_nodes_packed = r.u32()?;
        let left_lane_count = r.u32()?;
        let right_lane_count = r.u32()?;
        let lane_mask = r.u32()?;
        let left_roof_zone = r.u8()?;
        let right_roof_zone = r.u8()?;
        let surface_id_a = r.u8()?;
        let surface_id_b = r.u8()?;
        debug_assert_eq!(r.pos - start, VROAD_BLOCK_SIZE);
        vroad.push(VRoad {
            ref_pt,
            normal,
            forward,
            right,
            left_wall,
            right_wall,
            left_lane_width,
            right_lane_width,
            mirror_nodes_packed,
            left_lane_count,
            right_lane_count,
            lane_mask,
            left_roof_zone,
            right_roof_zone,
            surface_id_a,
            surface_id_b,
        });
    }

    let mut headers = Vec::with_capacity(n_blocks);
    for _ in 0..n_blocks {
        let start = r.pos;
        r.need(TRACK_BLOCK_HEADER_SIZE)?;
        let mut sz = [0u32; 11];
        for s in &mut sz {
            *s = r.u32()?;
        }
        r.pos = start + 88;
        let n_vertices = r.u32()?;
        let _hi = r.u32()?;
        let _lo = r.u32()?;
        let _med = r.u32()?;
        let _dup = r.u32()?;
        let _obj_vert = r.u32()?;
        r.pos = start + 120;
        let centre = r.vec3()?;
        // Round 654: `sub_435280`'s `a2 = &block + 132` (4 corner points).
        r.pos = start + 132;
        let mut pt_bounding = [[0.0f32; 3]; 4];
        for corner in &mut pt_bounding {
            *corner = r.vec3()?;
        }
        // Round 653: the 300-entry nbdData table at +180 (i16 block, i16 lod).
        // `sub_437770` skips exactly `block == -1`; anything else negative is
        // malformed data, which we ignore instead of indexing out of bounds.
        r.pos = start + 180;
        let mut neighbours = Vec::new();
        for _ in 0..300 {
            let block = r.i16()?;
            let lod = r.i16()?;
            if block >= 0 {
                neighbours.push(BlockNeighbour {
                    block: block as u16,
                    lod,
                });
            }
        }
        r.pos = start + 1380;
        let mut nobj = [0u32; 4];
        for n in &mut nobj {
            *n = r.u32()?;
            r.u32()?;
        }
        r.pos = start + 1412;
        let n_polygons = r.u32()?;
        let pt_min = r.vec3()?;
        let pt_max = r.vec3()?;
        r.pos = start + 1448;
        let n_xobj = r.u32()?;
        r.u32()?;
        let n_polyobj = r.u32()?;
        r.u32()?;
        let n_sounds = r.u32()?;
        r.u32()?;
        let n_lights = r.u32()?;
        r.u32()?;
        r.pos = start + TRACK_BLOCK_HEADER_SIZE;
        headers.push(Header {
            sz,
            n_vertices,
            n_xobj,
            n_polyobj,
            n_sounds,
            n_lights,
            nobj,
            n_polygons,
            centre,
            pt_min,
            pt_max,
            pt_bounding,
            neighbours,
        });
    }

    let mut blocks = Vec::with_capacity(n_blocks);
    for h in headers {
        if h.n_vertices as usize > 200_000
            || h.n_polygons as usize > 200_000
            || h.sz.iter().any(|&s| s > 200_000)
        {
            return Err(AssetError::BadValue("FRD block counts"));
        }
        let mut block = Block {
            centre: h.centre,
            pt_min: h.pt_min,
            pt_max: h.pt_max,
            pt_bounding: h.pt_bounding,
            neighbours: h.neighbours,
            ..Default::default()
        };
        for _ in 0..h.n_vertices {
            block.vertices.push(r.vec3()?);
        }
        for _ in 0..h.n_vertices {
            block.shading.push(r.u32()?);
        }
        // POLYVROADDATA + RefExtraObject + RefExtraObject2 + Sound + Light.
        // Compute in u64 so corrupted 32-bit fields cannot wrap and turn into
        // a short skip that reinterprets following bytes as polygons.
        let skip_bytes = (h.n_polygons as u64)
            .checked_mul(24)
            .and_then(|a| {
                (h.n_xobj as u64 + h.n_polyobj as u64)
                    .checked_mul(20)
                    .and_then(|b| a.checked_add(b))
            })
            .and_then(|a| {
                (h.n_sounds as u64 + h.n_lights as u64)
                    .checked_mul(16)
                    .and_then(|b| a.checked_add(b))
            })
            .and_then(|v| usize::try_from(v).ok())
            .ok_or(AssetError::BadValue("FRD block counts"))?;
        r.skip(skip_bytes)?;
        for chunk in 0..11u32 {
            for _ in 0..h.sz[chunk as usize] {
                let mut poly = read_polygon(&mut r)?;
                poly.chunk = chunk as u8;
                block.polygons.push(poly);
            }
        }
        for chunk in 0..4 {
            let n = h.nobj[chunk] as usize;
            block
                .objects
                .extend(read_object_chunk(&mut r, n, chunk as u8)?);
        }
        blocks.push(block);
    }

    let mut global_objects = Vec::new();
    for _ in 0..2 {
        if r.pos + 4 > data.len() {
            break;
        }
        let n = r.u32()? as usize;
        if n > 4096 {
            return Err(AssetError::BadValue("FRD global object count"));
        }
        global_objects.extend(read_object_chunk(&mut r, n, u8::MAX)?);
    }

    if r.pos != data.len() {
        log::warn!(
            "FRD: parsed {} of {} bytes ({} trailing)",
            r.pos,
            data.len(),
            data.len() - r.pos
        );
    }

    Ok(Track {
        vroad,
        blocks,
        global_objects,
    })
}

fn read_polygon(r: &mut Reader<'_>) -> Result<Polygon, AssetError> {
    r.need(POLYGON_SIZE)?;
    let b = &r.data[r.pos..r.pos + POLYGON_SIZE];
    let u16_at = |o: usize| u16::from_le_bytes([b[o], b[o + 1]]);
    let p = Polygon {
        v: [u16_at(0), u16_at(2), u16_at(4), u16_at(6)],
        texture: u16_at(8),
        texflags: u16_at(10),
        animflags: b[12],
        chunk: 0,
    };
    r.pos += POLYGON_SIZE;
    Ok(p)
}

fn read_object_chunk(
    r: &mut Reader<'_>,
    n: usize,
    object_chunk: u8,
) -> Result<Vec<Object>, AssetError> {
    if n == 0 {
        return Ok(Vec::new());
    }
    if n > 4096 {
        return Err(AssetError::BadValue("FRD object count"));
    }
    let mut headers = Vec::with_capacity(n);
    for _ in 0..n {
        let kind = r.u32()?;
        let index = r.u32()?;
        let _unknown1 = r.u32()?;
        let position = r.vec3()?;
        let _size = r.u32()?;
        let _unknown2 = r.u32()?;
        let n_vertices = r.u32()?;
        let _u3a = r.u32()?;
        let _u3b = r.u32()?;
        let n_polygons = r.u32()?;
        let _unknown4 = r.u32()?;
        if n_vertices as usize > 200_000 || n_polygons as usize > 200_000 {
            return Err(AssetError::BadValue("FRD object counts"));
        }
        headers.push((kind, index, position, n_vertices, n_polygons));
    }
    let mut objects = Vec::with_capacity(n);
    for (kind, index, position, nv, np) in headers {
        let mut obj = Object {
            kind,
            index,
            position,
            object_chunk,
            ..Default::default()
        };
        match kind {
            3 => {
                // animated: u16 unknown, u8 type, u8 id, u16 keyframes, u16 delay
                r.need(8)?;
                let nk = u16::from_le_bytes([r.data[r.pos + 4], r.data[r.pos + 5]]) as usize;
                r.skip(8 + nk * 20)?;
            }
            6 => r.skip(72)?,
            _ => {}
        }
        for _ in 0..nv {
            obj.vertices.push(r.vec3()?);
        }
        for _ in 0..nv {
            obj.shading.push(r.u32()?);
        }
        for _ in 0..np {
            obj.polygons.push(read_polygon(r)?);
        }
        objects.push(obj);
    }
    Ok(objects)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_garbage() {
        assert!(parse(&[0u8; 64]).is_err());
    }

    #[test]
    fn block_header_parses_valid_nbd_data_entries_in_table_order() {
        // Round 653: nbdData[300] at block header +180 (i16 block, i16 lod).
        let mut frd = vec![0u8; 36];
        frd[..4].copy_from_slice(&[0x58, 0x00, 0xEF, 0xBE]);
        frd[32..36].copy_from_slice(&8u32.to_le_bytes()); // 8 VRoad -> 1 block
        frd.resize(36 + 8 * VROAD_BLOCK_SIZE, 0);
        let hdr = frd.len();
        frd.resize(hdr + TRACK_BLOCK_HEADER_SIZE, 0);
        let mut put = |slot: usize, block: i16, lod: i16| {
            frd[hdr + 180 + 4 * slot..hdr + 180 + 4 * slot + 2]
                .copy_from_slice(&block.to_le_bytes());
            frd[hdr + 180 + 4 * slot + 2..hdr + 180 + 4 * slot + 4]
                .copy_from_slice(&lod.to_le_bytes());
        };
        // Real unused slots are (-1,-1); the zero-filled synthetic header must
        // start from that, otherwise every remaining slot is a valid (0,0).
        for slot in 0..300 {
            put(slot, -1, -1);
        }
        put(0, -1, -1); // empty slot
        put(1, 3, -1); // valid, distance LOD
        put(2, -1, 5); // empty block index wins over any lod
        put(3, 130, 2); // valid, explicit LOD override
        put(299, 0, 0);
        // Round 654: ptBounding at block header +132 (4 x vec3).
        for (i, v) in [11.0f32, 22.0, 33.0, 44.0].iter().enumerate() {
            frd[hdr + 132 + i * 4..hdr + 136 + i * 4]
                .copy_from_slice(&v.to_le_bytes());
        }
        let track = parse(&frd).expect("synthetic FRD with one block header");
        assert_eq!(
            track.blocks[0].neighbours,
            vec![
                BlockNeighbour { block: 3, lod: -1 },
                BlockNeighbour { block: 130, lod: 2 },
                BlockNeighbour { block: 0, lod: 0 },
            ]
        );
        assert_eq!(track.blocks[0].pt_bounding[0], [11.0, 22.0, 33.0]);
        assert_eq!(track.blocks[0].pt_bounding[1], [44.0, 0.0, 0.0]);
    }

    #[test]
    fn quad_triangulation() {
        let quad = Polygon {
            v: [0, 1, 2, 3],
            ..Default::default()
        };
        assert_eq!(quad.triangles().len(), 2);
        let tri = Polygon {
            v: [0, 1, 2, 2],
            ..Default::default()
        };
        assert_eq!(tri.triangles().len(), 1);
    }

    // Full 84-byte records copied from pairfinal's loaded HILLS VRoad[1087]
    // (0x05C3702C; byte-identical to TR.FRD +36; Round-308/309 artifacts).
    // Tuple: (raw record hex, left_width, right_width, left_count, right_count,
    //         lane_mask, left_roof, right_roof, surface_a, surface_b).
    type HillsTailSample = (&'static str, f32, f32, u32, u32, u32, u8, u8, u8, u8);
    const HILLS_TAIL_SAMPLES: [HillsTailSample; 12] = [
        ("00e266bf00d04bbd80c8f33f0000000000007c3f0000000000004a3f00000000000018bf00001abf00000000000048bf3fc39d413fc39d410000904000009040ffffffff0100000001000000f007000004030000", 4.5, 4.5, 1, 1, 2032, 4, 3, 0, 0),
        ("b6adcd4220a89bc04eeba1c3000000bd00007c3f000080bc000066bf000000bd0000ccbe0000d4be000000000000663f2af03d412af03d410000004000004040ffffffff0200000001000000c007000004040000", 2.0, 3.0, 2, 1, 1984, 4, 4, 0, 0),
        ("e0a7d041c026d3c0481cd6c30000000000007c3f0000c03c000058be0000c03c000076bf000074bf000000000000803efc407c41bd303d410000804000004040ffffffff0200000002000000e007000004040000", 4.0, 3.0, 2, 2, 2016, 4, 4, 0, 0),
        ("26d0dfc2b0e10041d2e9fec30000d03d00007a3f0000f03d000026bf0000203e00003abf00003abf0000000000002a3ff4fc3c41f4fc3c410000804000008040ffffffff0100000001000000c003000002020404", 4.0, 4.0, 1, 1, 960, 2, 2, 4, 4),
        ("94dee5c280c70c41ab4e00c40000d03d00007a3f0000f03d000026bf0000203e00003abf00003cbf000000000000283f60183d4160183d410000804000008040ffffffff0100000001000000c003000004040202", 4.0, 4.0, 1, 1, 960, 4, 4, 2, 2),
        ("703023c310449741f1990ac40000003e00007a3f0000803d00005ebf0000083e0000e8be0000f0be0000000000005e3f86443d418644bd410000a04000004040ffffffff0100000002000000f803000004040202", 5.0, 3.0, 1, 2, 1016, 4, 4, 2, 2),
        ("50c6f9c340931442827a1dc40000000000007c3f00000000000076bf00000000000070be000080be000000000000743fbd303d419da89d410000e0400000c040ffffffff0100000002000000e003000005050000", 7.0, 6.0, 1, 2, 992, 5, 5, 0, 0),
        ("0b8f29c4f0041442ecef11c40000000000007c3f00000000000074bf000000000000883e0000903e000000000000723fdd5c3d4163cd9d410000e0400000c040ffffffff0100000002000000e023000005050000", 7.0, 6.0, 1, 2, 9184, 5, 5, 0, 0),
        ("4ed7bcc4809f05c0a0db85c00000000000007c3f000000bc0000b03e0000003c00006c3f00006a3f000000000000bcbe19a7dc4183213d410000804000008040ffffffff0100000001000000c00f000004040101", 4.0, 4.0, 1, 1, 4032, 4, 4, 1, 1),
        ("38d492c4708ec54132c9e3430000803c00007c3f000060bd0000463f0000c03c00001c3f0000243f000040bd000040bfe781fc416d613d410000804000008040ffffffff0100000001000000c01f000003040000", 4.0, 4.0, 1, 1, 8128, 3, 4, 0, 0),
        ("a0cca4c220a8f5404c207c420000c03d00007a3f000090bd00004c3f000000be000012bf000014bf0000000000004cbf14859d4118063d410000804000008040ffffffff0100000001000000c007000004040000", 4.0, 4.0, 1, 1, 1984, 4, 4, 0, 0),
        ("409691c0006098bc005c97400000003c00007c3f000000000000463f000000bc00001cbf00001cbf00000000000046bf6d8b9d416d8b9d410000904000009040ffffffff0100000001000000f007000004030000", 4.5, 4.5, 1, 1, 2032, 4, 3, 0, 0),
    ];

    // COUNTRY TR.FRD nodes 450 and 517: a non-negative mirror-link pair from
    // the 29-track survey (82 non-negative +64 links and 114 +66 links over
    // 32,090 records). Their +66 high i16 values 517/450 are reciprocal links.
    const COUNTRY_MIRROR_450: &str = "bb29c0c3c019b7c06e93f0c30000003d00007c3f0000003c00006ebf0000003d0000a8be0000a8be0000000000006e3f9c4a3d419c4a3d410000c0400000c040ffff05020100000001000000e007000005000000";
    const COUNTRY_MIRROR_517: &str = "be10c4c3c03e11407fc7e7c30000b03d00007c3f0000203d0000643f0000d0bd0000d43e0000d43e00000000000066bf2af03d412af03d410000c0400000c040ffffc2010100000001000000e017000005000000";

    fn raw_record(hex: &str) -> [u8; VROAD_BLOCK_SIZE] {
        assert_eq!(hex.len(), VROAD_BLOCK_SIZE * 2);
        let mut out = [0u8; VROAD_BLOCK_SIZE];
        for (i, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap();
        }
        out
    }

    fn parse_vroad_bytes(records: &[u8]) -> Track {
        assert_eq!(records.len() % VROAD_BLOCK_SIZE, 0);
        let n = records.len() / VROAD_BLOCK_SIZE;
        let n_blocks = n.div_ceil(8);
        let mut frd = vec![0u8; 36];
        frd[..4].copy_from_slice(&[0x58, 0x00, 0xEF, 0xBE]);
        frd[28..32].copy_from_slice(&((n_blocks - 1) as u32).to_le_bytes());
        frd[32..36].copy_from_slice(&(n as u32).to_le_bytes());
        frd.extend_from_slice(records);
        // The parser must land exactly on the zero block headers after
        // consuming num_vroad * 84 bytes; trailing zeros then parse as an empty
        // TrackBlock set and the global object loop stops at EOF.
        frd.resize(frd.len() + n_blocks * TRACK_BLOCK_HEADER_SIZE, 0);
        let track = parse(&frd).expect("synthetic FRD with real VRoad records");
        assert_eq!(track.vroad.len(), n);
        track
    }

    fn parse_vroad_records(records: &[&str]) -> Track {
        let mut raw = Vec::with_capacity(records.len() * VROAD_BLOCK_SIZE);
        for hex in records {
            raw.extend_from_slice(&raw_record(hex));
        }
        parse_vroad_bytes(&raw)
    }

    fn hills_tail_sample_track() -> Track {
        let records: Vec<&str> = HILLS_TAIL_SAMPLES.iter().map(|r| r.0).collect();
        parse_vroad_records(&records)
    }

    #[test]
    fn vroad_layout_matches_round309_memory_symbols_offsets() {
        assert_eq!(std::mem::size_of::<VRoad>(), VROAD_BLOCK_SIZE);
        assert_eq!(std::mem::offset_of!(VRoad, ref_pt), 0);
        assert_eq!(std::mem::offset_of!(VRoad, left_wall), 48);
        assert_eq!(std::mem::offset_of!(VRoad, right_wall), 52);
        assert_eq!(std::mem::offset_of!(VRoad, left_lane_width), 56);
        assert_eq!(std::mem::offset_of!(VRoad, right_lane_width), 60);
        assert_eq!(std::mem::offset_of!(VRoad, mirror_nodes_packed), 64);
        assert_eq!(std::mem::offset_of!(VRoad, left_lane_count), 68);
        assert_eq!(std::mem::offset_of!(VRoad, right_lane_count), 72);
        assert_eq!(std::mem::offset_of!(VRoad, lane_mask), 76);
        assert_eq!(std::mem::offset_of!(VRoad, left_roof_zone), 80);
        assert_eq!(std::mem::offset_of!(VRoad, right_roof_zone), 81);
        assert_eq!(std::mem::offset_of!(VRoad, surface_id_a), 82);
        assert_eq!(std::mem::offset_of!(VRoad, surface_id_b), 83);
    }

    #[test]
    fn parses_round309_hills_vroad_tail_from_real_raw_bytes() {
        let track = hills_tail_sample_track();
        for (i, &(_, lw, rw, lc, rc, mask, lroof, rroof, sa, sb)) in
            HILLS_TAIL_SAMPLES.iter().enumerate()
        {
            let v = &track.vroad[i];
            assert_eq!(v.left_lane_width, lw, "node sample {i} left width");
            assert_eq!(v.right_lane_width, rw, "node sample {i} right width");
            assert_eq!(v.left_lane_count, lc, "node sample {i} left count");
            assert_eq!(v.right_lane_count, rc, "node sample {i} right count");
            assert_eq!(v.lane_mask, mask, "node sample {i} lane mask");
            assert_eq!(v.left_roof_zone, lroof, "node sample {i} left roof");
            assert_eq!(v.right_roof_zone, rroof, "node sample {i} right roof");
            assert_eq!(v.surface_id_a, sa, "node sample {i} surface a");
            assert_eq!(v.surface_id_b, sb, "node sample {i} surface b");
            assert_eq!(v.mirror_nodes_packed, 0xFFFF_FFFF, "HILLS has no mirror");
            assert_eq!(v.mirror_node_a(), -1);
            assert_eq!(v.mirror_node_b(), -1);
        }
        // Full-record checks: existing head fields still come from the same
        // record and bytes 0..56 were not shifted by the new tail reads.
        let v0 = &track.vroad[0];
        assert_eq!(v0.ref_pt[0].to_bits(), 0xbf66_e200);
        assert_eq!(v0.left_wall.to_bits(), 0x419d_c33f);
        assert_eq!(v0.right_wall.to_bits(), 0x419d_c33f);
        assert_eq!(track.vroad[10].ref_pt[0].to_bits(), 0xc2a4cca0);
    }

    #[test]
    fn round309_hills_tail_invariants_cross_check() {
        let track = hills_tail_sample_track();
        let mut holes = 0;
        let mut equal_a = 0;
        let mut superset_b = 0;
        for v in &track.vroad {
            assert!(v.left_lane_width.is_finite() && v.left_lane_width >= 0.0);
            assert!(v.right_lane_width.is_finite() && v.right_lane_width >= 0.0);
            assert!(v.left_lane_count <= 4 && v.right_lane_count <= 4);
            assert!(v.lane_mask <= 0xFFFF);
            let lanes: Vec<u32> = (0..14)
                .filter(|lane| v.lane_mask & (1 << (14 - lane)) != 0)
                .collect();
            assert!(lanes.iter().all(|&lane| lane <= 13));
            let a: Vec<u32> = (6 - v.left_lane_count..8 + v.right_lane_count).collect();
            let b: Vec<u32> = (7 - v.left_lane_count..7 + v.right_lane_count).collect();
            if lanes == a {
                equal_a += 1;
            }
            if b.iter().all(|lane| lanes.contains(lane)) {
                superset_b += 1;
            }
            if let (Some(&first), Some(&last)) = (lanes.first(), lanes.last()) {
                if last - first + 1 != lanes.len() as u32 {
                    holes += 1;
                }
            }
            assert!(v.left_roof_zone <= 5 && v.right_roof_zone <= 5);
            assert!(v.surface_id_a <= 4 && v.surface_id_b <= 4);
        }
        assert_eq!(superset_b, HILLS_TAIL_SAMPLES.len());
        assert_eq!(holes, 1); // node 291 in this sample subset
        assert_eq!(equal_a, 5); // nodes 92/123/159/160/250
                                // Cross-check the actual bit decoding for representative records.
        let v159 = &track.vroad[3];
        let lanes_159: Vec<u32> = (0..14)
            .filter(|lane| v159.lane_mask & (1 << (14 - lane)) != 0)
            .collect();
        assert_eq!(lanes_159, vec![5, 6, 7, 8]);
        let v291 = &track.vroad[7];
        let lanes_291: Vec<u32> = (0..14)
            .filter(|lane| v291.lane_mask & (1 << (14 - lane)) != 0)
            .collect();
        assert_eq!(lanes_291, vec![1, 5, 6, 7, 8, 9]);
        // tail.json: HILLS +80==2 <-> +82==4 in 38/39 nodes. In this subset
        // node 159 is the only roof_zone ==2 sample; both surface ids are 4.
        assert_eq!(v159.left_roof_zone, 2);
        assert_eq!(v159.surface_id_a, 4);
    }

    #[test]
    fn decodes_inferred_mirror_nodes_packed_as_two_i16_links() {
        let track = parse_vroad_records(&[COUNTRY_MIRROR_450, COUNTRY_MIRROR_517]);
        let a = &track.vroad[0];
        assert_eq!(a.mirror_nodes_packed, 0x0205_FFFF);
        assert_eq!(a.mirror_node_a(), -1);
        assert_eq!(a.mirror_node_b(), 517);
        assert_eq!(a.left_lane_width, 6.0);
        assert_eq!(a.right_lane_width, 6.0);
        assert_eq!((a.left_lane_count, a.right_lane_count), (1, 1));
        assert_eq!(a.lane_mask, 2016);
        assert_eq!(a.left_roof_zone, 5);
        assert_eq!(a.right_roof_zone, 0);
        assert_eq!((a.surface_id_a, a.surface_id_b), (0, 0));

        let b = &track.vroad[1];
        assert_eq!(b.mirror_nodes_packed, 0x01C2_FFFF);
        assert_eq!(b.mirror_node_a(), -1);
        assert_eq!(b.mirror_node_b(), 450);
        assert_eq!(b.lane_mask, 6112);
        assert_eq!((b.surface_id_a, b.surface_id_b), (0, 0));
    }

    #[test]
    #[ignore = "requires local Round-308 artifact build/recon/extracted/pairfinal_phase1/vroad/vroad.bin"]
    fn round309_full_hills_tail_invariants_from_local_vroad_bin() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../build/recon/extracted/pairfinal_phase1/vroad/vroad.bin"
        );
        let raw = std::fs::read(path).expect("local pairfinal VRoad bin");
        assert_eq!(raw.len(), 1087 * VROAD_BLOCK_SIZE);
        let track = parse_vroad_bytes(&raw);
        assert_eq!(track.vroad.len(), 1087);

        let mut lc = [0usize; 5];
        let mut rc = [0usize; 5];
        let mut lroof = [0usize; 6];
        let mut rroof = [0usize; 6];
        let mut surf = [0usize; 8];
        let mut holes = 0;
        let mut equal_a = 0;
        let mut superset_b = 0;
        let mut masks = std::collections::BTreeSet::new();
        let mut used_bits = 0u32;
        for v in &track.vroad {
            assert!(v.left_lane_width.is_finite() && v.left_lane_width >= 2.0);
            assert!(v.right_lane_width.is_finite() && v.right_lane_width >= 2.0);
            assert_eq!(v.mirror_node_a(), -1);
            assert_eq!(v.mirror_node_b(), -1);
            lc[v.left_lane_count as usize] += 1;
            rc[v.right_lane_count as usize] += 1;
            lroof[v.left_roof_zone as usize] += 1;
            rroof[v.right_roof_zone as usize] += 1;
            surf[v.surface_id_a as usize] += 1;
            assert_eq!(v.surface_id_a, v.surface_id_b);
            assert!(v.lane_mask <= 0xFFFF);
            masks.insert(v.lane_mask);
            used_bits |= v.lane_mask;
            let lanes: Vec<u32> = (0..14)
                .filter(|lane| v.lane_mask & (1 << (14 - lane)) != 0)
                .collect();
            let a: Vec<u32> = (6 - v.left_lane_count..8 + v.right_lane_count).collect();
            let b: Vec<u32> = (7 - v.left_lane_count..7 + v.right_lane_count).collect();
            if lanes == a {
                equal_a += 1;
            }
            if b.iter().all(|lane| lanes.contains(lane)) {
                superset_b += 1;
            }
            if let (Some(&first), Some(&last)) = (lanes.first(), lanes.last()) {
                if last - first + 1 != lanes.len() as u32 {
                    holes += 1;
                }
            }
        }
        assert_eq!(lc, [0, 1052, 35, 0, 0]);
        assert_eq!(rc, [0, 819, 268, 0, 0]);
        assert_eq!(lroof, [0, 0, 39, 154, 634, 260]);
        assert_eq!(rroof, [0, 0, 41, 157, 770, 119]);
        assert_eq!(surf[..5], [756, 118, 172, 0, 41]);
        assert_eq!(masks.len(), 22);
        assert_eq!(used_bits, 0b11_1111_1111_1000);
        assert_eq!(holes, 27);
        assert_eq!(equal_a, 441);
        assert_eq!(superset_b, 1087);
        let left_widths = [2.0f32, 3.0, 4.0, 4.5, 5.0, 6.0, 7.0].map(|w| {
            track
                .vroad
                .iter()
                .filter(|v| v.left_lane_width == w)
                .count()
        });
        let right_widths = [2.0f32, 3.0, 4.0, 4.5, 5.0, 6.0, 7.0].map(|w| {
            track
                .vroad
                .iter()
                .filter(|v| v.right_lane_width == w)
                .count()
        });
        assert_eq!(left_widths, [2, 5, 783, 2, 15, 15, 265]);
        assert_eq!(right_widths, [2, 26, 774, 2, 15, 227, 41]);
    }
}
