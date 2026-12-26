//! Round 653 — retail static-sector rule pieces, decompiled and dump-verified.
//!
//! `sub_437770` walks `block[current_sector].nbdData[0..300]`
//! (`sub_4338F0`: sector = `sub_43ADC0() >> 3`), and for every valid block it
//! applies the distance² gate and the `sub_435280` bbox gate. Inside that gate
//! it calls `sub_434690` for a *per-block* set of static chunks chosen from the
//! LOD (`v51 -> v50`) and from the fixed layers 7/8/9/10, plus chunk 6 when
//! `v50 == 4`. The captured Round 590 `NFS4_FRD_SECTOR_VISIBLE_SET=union` /
//! `NFS4_FRD_SECTOR_LAYER_MASK=1` sets are therefore not arbitrary capture
//! data: they are what this rule produces for tick451 when the current sector
//! is 133 and both views (0 = main, 1 = mirror) are taken into account.
//!
//! Round 653 landed the rule-only part; the default render path was not wired
//! yet (see build/recon/round653/s4_sector_REPORT.md).
//!
//! Round 654 adds the runtime half: a `sub_435280` port (`block_bbox_gate`),
//! the two retail view descriptors built from one camera pose
//! (`retail_main_view` / `retail_mirror_view`) and `evaluate_sector_rule`,
//! which filters the current sector's static `nbdData` candidates through the
//! distance gate, the bbox gate and the per-block LOD `434690` call set.
//!
//! The mirror view is not a separate camera: the retail frame at tick320
//! (Round 596 `S01`, 0x435280 view1 input blobs) has `view1` at the same
//! position as `view0` with basis `(-right, up, -forward)` and its own
//! thresholds (block distance 100, LOD 40/80, LOD forced to 0).  The engine
//! draws its rear-view mirror from a different (approximate) camera; Round
//! 654 first enabled the rule only for the verified tick451 fixture.
//!
//! Round 656 generalizes the descriptor to any camera state: only pose and
//! basis come from the camera; the guard/fov numbers are global render state
//! (`sub_453E60` / `sub_453F10`, the tick451 capture being the 4K instance)
//! and the radii/LOD thresholds are global view settings (`sub_438C30` /
//! `sub_438250`: the tick451 capture has detail level 0, which collapses the
//! main LOD thresholds onto its 500 m radius).  `SectorViewport::main_for_frame`
//! / `mirror_for_frame` rebuild those fields from the engine's current logical
//! viewport and fov; `RetailViewSettings` models the detail-level tables.

use nfs4_assets::frd::BlockNeighbour;

/// `sub_433890`: distance LOD class (`0`, `1` or `2`).
///
/// `inner2` / `outer2` are the squares of the view thresholds at
/// `*(dword_655B94 + 0x3c)` / `+ 0x40` (both 500.0 for pairfinal view0, so
/// every block inside the 500 m gate is class 2). A mirror view (`view_index
/// == 1`) always returns 0.
pub fn distance_lod(view_index: u32, dist2: f32, inner2: f32, outer2: f32) -> u8 {
    if view_index == 1 {
        return 0;
    }
    if outer2 < dist2 {
        return 0;
    }
    if inner2 >= dist2 {
        return 2;
    }
    1
}

/// `unk_5AEF48[12 * lod].second`: the first chunk of the LOD pair (`v50`).
///
/// The three 12-byte entries are `[1, 0, 600]`, `[2, 2, 500]`, `[3, 4, 400]`,
/// so `v50` is 0, 2 or 4 for LOD 0, 1 or 2.
pub fn static_layer_pair(lod: u8) -> Option<u8> {
    match lod {
        0 => Some(0),
        1 => Some(2),
        2 => Some(4),
        _ => None,
    }
}

/// Resolve `v51` exactly as `sub_437770` does for one `nbdData` entry:
/// an explicit entry LOD wins, `-1` falls back to `sub_433890`, and a mirror
/// view forces 0 afterwards. Returns `None` for an out-of-range entry LOD.
pub fn block_lod(
    view_index: u32,
    entry_lod: i16,
    dist2: f32,
    inner2: f32,
    outer2: f32,
) -> Option<u8> {
    if view_index == 1 {
        return Some(0);
    }
    if entry_lod >= 0 {
        return u8::try_from(entry_lod).ok().filter(|lod| *lod <= 2);
    }
    Some(distance_lod(view_index, dist2, inner2, outer2))
}

/// Static `sub_434690` chunk call set (`437770`) for one block and one view.
///
/// Order: `v50`, `v50 + 1`, 7, 8, 9, 10, plus 6 when `v50 == 4`.
/// `chunk10_enabled` is `dword_7C4CF8 == 0 && dword_7C4CFC == 0` (both 0 in
/// the tick451 capture). The caller still applies the per-quad `sub_434690`
/// decision; this is only which chunk arrays are visited at all.
pub fn static_chunk_call_mask(v50: u8, chunk10_enabled: bool) -> u16 {
    if v50 > 4 {
        return 0;
    }
    let mut mask = (1u16 << v50) | (1u16 << (v50 + 1)) | (1 << 7) | (1 << 8) | (1 << 9);
    if chunk10_enabled {
        mask |= 1 << 10;
    }
    if v50 == 4 {
        mask |= 1 << 6;
    }
    mask
}

// ---------------------------------------------------------------------------
// Round 654 — runtime `sub_435280` bbox gate and the two view descriptors.
// ---------------------------------------------------------------------------

/// `flt_5B0950` @ 0x005B0950: 1446.825927734375 (projection.h in the dump).
pub const PROJ_H: f32 = f32::from_bits(0x44B4_DA6E);
/// `flt_5B0954` @ 0x005B0954: -1446.825927734375 (projection.v).
pub const PROJ_V: f32 = f32::from_bits(0xC4B4_DA6E);
/// `sub_435280` replaces a transformed corner z of exactly 0 with this float.
pub const GATE_Z_REPLACEMENT: f32 = f32::from_bits(0x3780_0080);
/// `flt_680F98` @ 0x00680F98: main-view x centre (validated for view0).
pub const MAIN_OFFSET_X: f32 = 1920.0;
/// `flt_680F9C` @ 0x00680F9C.
pub const MAIN_OFFSET_Y: f32 = 1020.0;

/// All per-view state read by `sub_437770` / `sub_435280` / `sub_433890`
/// (`view+0x08` position, `+0x38` translation, `+0x44` matrix, `+0x2c/+0x30/
/// +0x3c/+0x40` thresholds, and the shared viewport dwords at 0x680F78..9C).
/// The guard/limit fields below are the tick451 capture values: main view
/// `[0,3840]x[120,2040]`, mirror view `[1380,2245]x[14,311]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectorView {
    /// `view+8` (x, y, z): only x/z feed the block distance gate.
    pub position: [f32; 3],
    /// `view+0x38` (3 floats after the x87 dot products).
    pub translation: [f32; 3],
    /// `view+0x44`: `[right.x, up.x, forward.x, right.y, ...]`.
    pub matrix: [f32; 9],
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    /// `flt_5B0950` / `flt_5B0954` written by `sub_453F10` for the current
    /// view rectangle and fov.  They are render state, not camera pose: the
    /// tick451 values are +1446.825927734375 / -1446.825927734375.
    pub proj_h: f32,
    pub proj_v: f32,
    /// Square of `view+0x30` (block distance gate in `437770`).
    pub radius2: f32,
    /// Squares of `view+0x3c` / `view+0x40` for `sub_433890`.
    pub inner2: f32,
    pub outer2: f32,
    /// `dword_680F94` = 1.0.
    pub inv_z_limit: f32,
    /// `*(view) == 1`: `sub_433890`/`437770` force LOD 0.
    pub mirror: bool,
}

/// Viewport guard band + projection constants read by `sub_435280`
/// (`dword_680F78..84`, `flt_680F98/9C`, `flt_5B0950/54`).  They are set per
/// render pass by `sub_453E60` (guard) and `sub_453F10` (projection), i.e.
/// global render state, not part of the camera pose.  `TICK451_MAIN` and
/// `TICK451_MIRROR` are the captured instances; `main_for_frame` /
/// `mirror_for_frame` rebuild the same fields from the engine's current
/// logical viewport and vertical fov.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectorViewport {
    pub min_x: f32,
    pub max_x: f32,
    pub min_y: f32,
    pub max_y: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub proj_h: f32,
    pub proj_v: f32,
}

impl SectorViewport {
    /// Tick451 main pass: `0x680F78..84 = 0/3840/120/2040`,
    /// `flt_680F98/9C = 1920/1020`, `flt_5B0950/54 = ±1446.8259`.
    pub const TICK451_MAIN: Self = Self {
        min_x: 0.0,
        max_x: 3840.0,
        min_y: 120.0,
        max_y: 2040.0,
        offset_x: MAIN_OFFSET_X,
        offset_y: MAIN_OFFSET_Y,
        proj_h: PROJ_H,
        proj_v: PROJ_V,
    };
    /// Tick320 mirror pass (R596 S01): `0x680F78..84 = 1380/2245/14/311`,
    /// x centre 1812.5, y centre taken as the guard midpoint 162.5
    /// (`0x680F9C` was not captured).  The projection scale is the main one
    /// (Round 654 reproduced the tick451 view1 PASS set with it).
    pub const TICK451_MIRROR: Self = Self {
        min_x: 1380.0,
        max_x: 2245.0,
        min_y: 14.0,
        max_y: 311.0,
        offset_x: 1812.5,
        offset_y: 162.5,
        proj_h: PROJ_H,
        proj_v: PROJ_V,
    };

    /// Main 3D pass for a `width`x`height` logical viewport with vertical fov
    /// `fov_y` (radians).  `sub_453E60`/`51A120` set the main guard to the
    /// inner 1/18 band (`[0,W] x [H/18,17H/18]` at the tick451 3840x2160
    /// frame); `sub_453F10` gives `proj = 0.5*H/tan(fov_y/2)`; `flt_680F9C`
    /// is the retail principal point `17H/36` (1020 at 2160p, i.e. the
    /// `projection::RETAIL_NDC_Y_SHIFT` fraction).  These are all the tick451
    /// values scaled to the current frame.
    pub fn main_for_frame(width: f32, height: f32, fov_y: f32) -> Self {
        // Round744: `sub_453F10` computes the scale with the CRT double `tan`
        // and double divide, then stores f32 (same as `RetailView::from_camera`).
        // The f32 `tan` here was one ULP high at the tick451 fov.
        let proj = ((f64::from(height) / (f64::from(fov_y) * 0.5).tan()) * 0.5) as f32;
        Self {
            min_x: 0.0,
            max_x: width,
            min_y: height / 18.0,
            max_y: height * 17.0 / 18.0,
            offset_x: width * 0.5,
            offset_y: height * 17.0 / 36.0,
            proj_h: proj,
            proj_v: -proj,
        }
    }

    /// Mirror pass: the rear-view-mirror HUD quad.  Journal draw 7210 puts it
    /// at 1380..2245 x 14..311 on the 3840x2160 HUD canvas (= the geometry
    /// `draw_live_mirror` uses).  Centre = the rect centre; projection scale =
    /// the main pass (the tick320 capture only pinned the guard numbers).
    pub fn mirror_for_frame(width: f32, height: f32, fov_y: f32) -> Self {
        // Round744: same `sub_453F10` double-tan scale as the main viewport.
        let proj = ((f64::from(height) / (f64::from(fov_y) * 0.5).tan()) * 0.5) as f32;
        let min_x = 1380.0 / 3840.0 * width;
        let max_x = 2245.0 / 3840.0 * width;
        let min_y = 14.0 / 2160.0 * height;
        let max_y = 311.0 / 2160.0 * height;
        Self {
            min_x,
            max_x,
            min_y,
            max_y,
            offset_x: (min_x + max_x) * 0.5,
            offset_y: (min_y + max_y) * 0.5,
            proj_h: proj,
            proj_v: -proj,
        }
    }
}

/// `unk_5B0394..9C` (16.16 fixed point): detail factors when
/// `dword_7C4CF8 != 0`.  `unk_5B03A0..A8`: when `dword_7C4CF8 == 0`
/// (the tick451 value).  Read by `sub_438250`.
pub const DETAIL_FACTORS_ALT: [u32; 3] = [49152, 26869, 19660];
pub const DETAIL_FACTORS_DEFAULT: [u32; 3] = [65536, 36044, 26214];

/// Global view/detail settings read by `sub_438250` / `sub_438C30`
/// (`dword_7C3D3C`, `dword_7C4CF8`, `dword_7C4CFC`, `dword_7C4BEC`).
/// These are graphics settings, not camera state.  The tick451 capture has
/// all of them zero: `detail_level == 0` makes `sub_438250` collapse the
/// main record's two LOD thresholds onto its distance radius, which is why
/// the tick451 main view is 500/500/500/500.  Higher detail levels scale
/// radius and thresholds by the tables above; the mirror record keeps the
/// `sub_438C30` case-3 values 100/40/80 unless `shared_lod_thresholds`
/// (`dword_7C4BEC == 1`) makes both records use 440/60/92.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetailViewSettings {
    /// `dword_7C3D3C`: 0 (tick451) or 1..3; cycled by `sub_438550`.
    pub detail_level: i32,
    /// `dword_7C4CF8 != 0` (tick451 = false).
    pub alt_detail_table: bool,
    /// `dword_7C4BEC == 1` (tick451 = false).
    pub shared_lod_thresholds: bool,
    /// `dword_7C4CF8 == 0 && dword_7C4CFC == 0` (tick451 = true).
    pub chunk10_enabled: bool,
}

impl Default for RetailViewSettings {
    fn default() -> Self {
        Self {
            detail_level: 0,
            alt_detail_table: false,
            shared_lod_thresholds: false,
            chunk10_enabled: true,
        }
    }
}

impl RetailViewSettings {
    fn detail_factor(&self) -> i64 {
        let idx = (self.detail_level - 1).clamp(0, 2) as usize;
        let table = if self.alt_detail_table {
            DETAIL_FACTORS_ALT
        } else {
            DETAIL_FACTORS_DEFAULT
        };
        i64::from(table[idx])
    }

    /// `sub_438250`'s 16.16 fixed-point product (`(a*v)>>16`).
    fn fixed_mul(raw: i64, factor: i64) -> i64 {
        (raw * factor) >> 16
    }

    fn scaled(base: i64, factor: i64) -> f32 {
        Self::fixed_mul(base << 16, factor) as f32 / 65536.0
    }

    /// `(radius, inner, outer)` in metres for the main view record.
    pub fn main_thresholds(&self) -> (f32, f32, f32) {
        let factor = self.detail_factor();
        let (radius, inner, outer) = if self.shared_lod_thresholds {
            (440, 60, 92)
        } else {
            (500, 110, 150)
        };
        let radius = Self::scaled(radius, factor);
        if self.detail_level == 0 {
            return (radius, radius, radius);
        }
        (
            radius,
            Self::scaled(inner, factor),
            Self::scaled(outer, factor),
        )
    }

    /// `(radius, inner, outer)` in metres for the mirror view record.
    pub fn mirror_thresholds(&self) -> (f32, f32, f32) {
        if self.shared_lod_thresholds {
            return self.main_thresholds();
        }
        (100.0, 40.0, 80.0)
    }
}

/// `-view` starting from the camera pose's right/up/forward vectors.
fn matrix_of(right: [f32; 3], up: [f32; 3], forward: [f32; 3]) -> [f32; 9] {
    [
        right[0], up[0], forward[0], right[1], up[1], forward[1], right[2], up[2], forward[2],
    ]
}

/// `(-(p . b))` accumulated in f64 then narrowed, matching the x87 build of
/// `view+0x38` (the Round 592 `camera_translation` helper).
fn neg_dot(position: [f32; 3], basis: [f32; 3]) -> f32 {
    (-(position[0] as f64 * basis[0] as f64
        + position[1] as f64 * basis[1] as f64
        + position[2] as f64 * basis[2] as f64)) as f32
}

/// Main view (`view0`) for an arbitrary camera pose, with the guard band and
/// projection of the current render pass and the retail global view
/// settings.
pub fn main_view_with_viewport(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    viewport: SectorViewport,
    settings: RetailViewSettings,
) -> SectorView {
    let (radius, inner, outer) = settings.main_thresholds();
    SectorView {
        position,
        translation: [
            neg_dot(position, right),
            neg_dot(position, up),
            neg_dot(position, forward),
        ],
        matrix: matrix_of(right, up, forward),
        min_x: viewport.min_x,
        max_x: viewport.max_x,
        min_y: viewport.min_y,
        max_y: viewport.max_y,
        offset_x: viewport.offset_x,
        offset_y: viewport.offset_y,
        proj_h: viewport.proj_h,
        proj_v: viewport.proj_v,
        radius2: radius * radius,
        inner2: inner * inner,
        outer2: outer * outer,
        inv_z_limit: 1.0,
        mirror: false,
    }
}

/// Mirror view (`view1`): same position, basis `(-right, up, -forward)`
/// (Round 596 tick320 view1 blobs), with the mirror record's own thresholds
/// (LOD is forced to 0 anyway) and the mirror sub-viewport guard band.
pub fn mirror_view_with_viewport(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    viewport: SectorViewport,
    settings: RetailViewSettings,
) -> SectorView {
    let right1 = [-right[0], -right[1], -right[2]];
    let forward1 = [-forward[0], -forward[1], -forward[2]];
    let (radius, inner, outer) = settings.mirror_thresholds();
    SectorView {
        position,
        translation: [
            neg_dot(position, right1),
            neg_dot(position, up),
            neg_dot(position, forward1),
        ],
        matrix: matrix_of(right1, up, forward1),
        min_x: viewport.min_x,
        max_x: viewport.max_x,
        min_y: viewport.min_y,
        max_y: viewport.max_y,
        offset_x: viewport.offset_x,
        offset_y: viewport.offset_y,
        proj_h: viewport.proj_h,
        proj_v: viewport.proj_v,
        radius2: radius * radius,
        inner2: inner * inner,
        outer2: outer * outer,
        inv_z_limit: 1.0,
        mirror: true,
    }
}

/// Main view (`view0`) at the tick451 capture: 500 m block radius and
/// 500/500 LOD thresholds, full-screen guard band with the 120..2040 y window.
pub fn retail_main_view(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> SectorView {
    main_view_with_viewport(
        position,
        right,
        up,
        forward,
        SectorViewport::TICK451_MAIN,
        RetailViewSettings::default(),
    )
}

/// Mirror view (`view1`) at the tick451 capture: same position, basis
/// `(-right, up, -forward)` (Round 596 tick320 view1 blobs), block radius
/// 100, LOD thresholds 40/80 and the mirror sub-viewport guard band.
pub fn retail_mirror_view(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
) -> SectorView {
    mirror_view_with_viewport(
        position,
        right,
        up,
        forward,
        SectorViewport::TICK451_MIRROR,
        RetailViewSettings::default(),
    )
}

/// Return value of the `sub_435280` block-bbox gate (0 = pass).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BboxGateOutcome {
    /// One of the four bbox half-plane tests returned 0 early.
    EarlyAccept,
    /// The transformed corner depth test `|x|*scale < z || |y|*scale < z`
    /// returned 0 early.
    DepthAccept,
    /// Bitwise AND of the four projected corners' clip codes.
    ClipCode(u8),
}

impl BboxGateOutcome {
    pub fn ret(self) -> u32 {
        match self {
            Self::EarlyAccept | Self::DepthAccept => 0,
            Self::ClipCode(c) => u32::from(c),
        }
    }

    pub fn passes(self) -> bool {
        self.ret() == 0
    }
}

/// `sub_435280`: block bbox frustum gate.  Port of the Round 592 verified
/// model (`retail_dump_align592_a::r592_sub_435280_gate`) with the per-view
/// thresholds/guard band moved into [`SectorView`].  `scale_in` is the
/// `sub_43C150()` value capped at 1.0; the tick451 dump has 1.0.
pub fn block_bbox_gate(bbox: &[f32; 12], view: &SectorView, scale_in: f32) -> BboxGateOutcome {
    let p = |i: usize| [bbox[3 * i], bbox[3 * i + 1], bbox[3 * i + 2]];
    let (p0, p1, p2, p3) = (p(0), p(1), p(2), p(3));
    let sensor_x = view.position[0];
    let sensor_z = view.position[2];
    let c1 = (sensor_x - p2[0]) * (p1[2] - p2[2]) >= (p1[0] - p2[0]) * (sensor_z - p2[2]);
    let c2 = (sensor_z - p1[2]) * (p0[0] - p1[0]) <= (sensor_x - p1[0]) * (p0[2] - p1[2]);
    let c3 = (sensor_x - p3[0]) * (p2[2] - p3[2]) >= (p2[0] - p3[0]) * (sensor_z - p3[2]);
    let c4 = (p3[2] - p0[2]) * (sensor_x - p0[0]) >= (sensor_z - p0[2]) * (p3[0] - p0[0]);
    if c1 && c2 && c3 && c4 {
        return BboxGateOutcome::EarlyAccept;
    }
    let scale = if scale_in > 1.0 { 1.0 } else { scale_in };
    let mut points = [[0.0f32; 3]; 4];
    for (i, dst) in points.iter_mut().enumerate() {
        let q = p(i);
        let mut t = [
            q[0] * view.matrix[0] + q[1] * view.matrix[3] + q[2] * view.matrix[6],
            q[0] * view.matrix[1] + q[1] * view.matrix[4] + q[2] * view.matrix[7],
            q[0] * view.matrix[2] + q[1] * view.matrix[5] + q[2] * view.matrix[8],
        ];
        t[0] += view.translation[0];
        t[1] += view.translation[1];
        t[2] += view.translation[2];
        *dst = t;
        if t[0].abs() * scale < t[2] {
            return BboxGateOutcome::DepthAccept;
        }
        if t[1].abs() * scale < t[2] {
            return BboxGateOutcome::DepthAccept;
        }
    }
    let mut all = 0xFFu8;
    for t in points.iter() {
        let z = if t[2] == 0.0 {
            GATE_Z_REPLACEMENT
        } else {
            t[2]
        };
        let inv = 1.0f32 / z;
        let mut code;
        if inv < 0.0 || inv >= view.inv_z_limit {
            code = 16;
        } else {
            code = 0;
            let sx = view.proj_h * inv * t[0] + view.offset_x;
            let sy = view.proj_v * inv * t[1] + view.offset_y;
            if sy < 0.0 || sy < view.min_y {
                code = 8;
            } else if sy > view.max_y {
                code = 4;
            }
            if sx < 0.0 || sx < view.min_x {
                code |= 1;
            } else if sx > view.max_x {
                code |= 2;
            }
        }
        all &= code;
    }
    BboxGateOutcome::ClipCode(all)
}

/// One block's static geometry as used by the sector rule: `centre` is the
/// block header `+120` (only x/z are read) and `bbox` the four bbox corners at
/// `+132`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SectorBlockGeom {
    pub centre: [f32; 3],
    pub bbox: [f32; 12],
}

/// `437770` loop: `v49 = (view.z - centre.z)^2 + (view.x - centre.x)^2`.
pub fn block_distance2(view: &SectorView, block: &SectorBlockGeom) -> f32 {
    let dz = view.position[2] - block.centre[2];
    let dx = view.position[0] - block.centre[0];
    dz * dz + dx * dx
}

/// One view's `437770` gate decision for one candidate block.
pub fn view_accepts_block(view: &SectorView, block: &SectorBlockGeom) -> bool {
    let d2 = block_distance2(view, block);
    if view.radius2 < d2 {
        return false;
    }
    block_bbox_gate(&block.bbox, view, 1.0).passes()
}

/// Static chunks one view calls through `sub_434690` for a block:
/// `Some(mask)` if the distance+bbox gate passes, with the block's LOD resolved
/// by `437770` (`v51 -> v50 -> static_chunk_call_mask`); `None` when the block
/// is not visited in this view.  `chunk10_enabled` is `true` for tick451
/// (`7C4CF8 == 7C4CFC == 0`).
pub fn view_static_chunk_mask(
    view: &SectorView,
    block: &SectorBlockGeom,
    entry_lod: i16,
    chunk10_enabled: bool,
) -> Option<u16> {
    let d2 = block_distance2(view, block);
    if view.radius2 < d2 {
        return None;
    }
    if !block_bbox_gate(&block.bbox, view, 1.0).passes() {
        return None;
    }
    let lod = block_lod(
        u32::from(view.mirror),
        entry_lod,
        d2,
        view.inner2,
        view.outer2,
    )?;
    let v50 = static_layer_pair(lod)?;
    Some(static_chunk_call_mask(v50, chunk10_enabled))
}

/// The evaluated static-sector rule for the current state: both views'
/// block-gate PASS lists and, for every visited block, the union of the two
/// views' `434690` static chunk call sets (the engine draws main and mirror
/// from one index buffer, so the union is the conservative set that the
/// Round 566 captured matrix was produced from).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectorRuleOutcome {
    pub view0_pass: Vec<u16>,
    pub view1_pass: Vec<u16>,
    /// Sorted (block, 11-bit union chunk mask), only for visited blocks.
    pub chunk_masks: Vec<(u16, u16)>,
    /// Sorted `view0_pass ∪ view1_pass`.
    pub allowed_blocks: Vec<u16>,
}

impl SectorRuleOutcome {
    pub fn allowed(&self, block: u16) -> bool {
        self.allowed_blocks.binary_search(&block).is_ok()
    }

    pub fn chunk_mask(&self, block: u16) -> u16 {
        self.chunk_masks
            .binary_search_by_key(&block, |(b, _)| *b)
            .map(|i| self.chunk_masks[i].1)
            .unwrap_or(0)
    }

    /// Round 655: does `437770`'s block gate + `434690` chunk call set submit
    /// this chunk of this block?  The rule is per block and per chunk, so it
    /// governs every static FRD polygon of the block (quads, non-quad
    /// triangles and repeated-corner quads alike), not only
    /// `static_frd_quad_debug`'s unique-vertex quads.
    pub fn chunk_allowed(&self, block: u16, chunk: u8) -> bool {
        self.allowed(block) && chunk <= 10 && (self.chunk_mask(block) >> chunk) & 1 != 0
    }
}

/// Evaluate `437770` for both retail views from one camera pose:
/// sector candidate table -> distance gate -> `sub_435280` -> LOD call set.
/// `blocks` is indexed by block number (`None` = block absent).  The tick451
/// callers use `chunk10_enabled = true` (`7C4CF8 == 7C4CFC == 0`).
pub fn evaluate_sector_rule(
    view0: &SectorView,
    view1: &SectorView,
    candidates: &[BlockNeighbour],
    blocks: &[Option<SectorBlockGeom>],
    chunk10_enabled: bool,
) -> SectorRuleOutcome {
    let mut view0_pass = Vec::new();
    let mut view1_pass = Vec::new();
    let mut masks: Vec<(u16, u16)> = Vec::new();
    for nb in candidates {
        let Some(block) = blocks.get(nb.block as usize).and_then(|b| *b) else {
            continue;
        };
        let m0 = view_static_chunk_mask(view0, &block, nb.lod, chunk10_enabled);
        let m1 = view_static_chunk_mask(view1, &block, nb.lod, chunk10_enabled);
        if let Some(m) = m0 {
            view0_pass.push(nb.block);
            if let Some(slot) = masks.iter_mut().find(|(b, _)| *b == nb.block) {
                slot.1 |= m;
            } else {
                masks.push((nb.block, m));
            }
        }
        if let Some(m) = m1 {
            view1_pass.push(nb.block);
            if let Some(slot) = masks.iter_mut().find(|(b, _)| *b == nb.block) {
                slot.1 |= m;
            } else {
                masks.push((nb.block, m));
            }
        }
    }
    view0_pass.sort_unstable();
    view1_pass.sort_unstable();
    masks.sort_unstable_by_key(|(b, _)| *b);
    let mut allowed_blocks = view0_pass.clone();
    allowed_blocks.extend_from_slice(&view1_pass);
    allowed_blocks.sort_unstable();
    allowed_blocks.dedup();
    SectorRuleOutcome {
        view0_pass,
        view1_pass,
        chunk_masks: masks,
        allowed_blocks,
    }
}

// ---------------------------------------------------------------------------
// Round 654 — the verified tick451 fixture used to gate the default path.
// ---------------------------------------------------------------------------

/// tick451 camera pose (Round 507 `v6d_state_overlay.json` `tick451_camera`,
/// also `best_diagnostic.yaml` `countdown_camera` / `countdown_camera_basis`).
pub const TICK451_POSITION: [f32; 3] = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
pub const TICK451_RIGHT: [f32; 3] = [
    -0.5862345099449158,
    3.725290298461914e-07,
    -0.8100292682647705,
];
pub const TICK451_UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
pub const TICK451_FORWARD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];

/// R561 p1 hook: `437770`'s block gate PASS sets at tick451 (view0 main,
/// view1 mirror).  Round 654 derives both from the decompiled rule and the
/// TR.FRD HILLS block headers (`tick451_rule_gate_reproduces_...` test).
pub const TICK451_VIEW0_PASS: &[u16] = &[0, 1, 2, 3, 4, 5, 6, 7, 133, 134, 135];
pub const TICK451_VIEW1_PASS: &[u16] = &[130, 131, 132, 133];

/// The tick451 camera's nearest VRoad node is 1065 (`1065 >> 3 == 133`);
/// HILLS has 1087 VRoad samples.
pub const TICK451_VROAD_NODE: usize = 1065;
pub const TICK451_VROAD_SAMPLES: usize = 1087;
pub const TICK451_SECTOR: u16 = 133;

/// `block[133].nbdData` valid entries in table order, high-16 LOD all `-1`
/// (Round 653 verified against TR.FRD and the tick559 runtime dump).
pub const TICK451_CANDIDATES: &[(u16, i16)] = &[
    (0, -1),
    (1, -1),
    (2, -1),
    (3, -1),
    (4, -1),
    (5, -1),
    (6, -1),
    (128, -1),
    (129, -1),
    (130, -1),
    (131, -1),
    (132, -1),
    (133, -1),
    (134, -1),
    (135, -1),
    (7, -1),
];

/// Does the runtime state equal the verified tick451 fixture?  Round 654
/// used this as the default-path gate; Round 656 removed that gate (every
/// camera state is evaluated).  Kept as the fixture predicate for tests and
/// diagnostics.
pub fn is_tick451_state(
    position: [f32; 3],
    right: [f32; 3],
    up: [f32; 3],
    forward: [f32; 3],
    nearest_vroad_node: usize,
    vroad_samples: usize,
    sector: u16,
    candidates: &[BlockNeighbour],
) -> bool {
    position == TICK451_POSITION
        && right == TICK451_RIGHT
        && up == TICK451_UP
        && forward == TICK451_FORWARD
        && nearest_vroad_node == TICK451_VROAD_NODE
        && vroad_samples == TICK451_VROAD_SAMPLES
        && sector == TICK451_SECTOR
        && candidates.len() == TICK451_CANDIDATES.len()
        && candidates
            .iter()
            .zip(TICK451_CANDIDATES)
            .all(|(got, want)| got.block == want.0 && got.lod == want.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `437770` block-gate PASS sets at tick451 recorded by the Round 561 p1
    /// hook (view0 main / view1 mirror).
    const VIEW0_PASS: &[u16] = &[0, 1, 2, 3, 4, 5, 6, 7, 133, 134, 135];
    const VIEW1_PASS: &[u16] = &[130, 131, 132, 133];

    /// HILLS block 133 `nbdData` (TR.FRD header +180, 300 slots; valid entries
    /// in table order). All 16 LOD fields are `-1`.
    const SECTOR_133_NBD: &[(u16, i16)] = &[
        (0, -1),
        (1, -1),
        (2, -1),
        (3, -1),
        (4, -1),
        (5, -1),
        (6, -1),
        (128, -1),
        (129, -1),
        (130, -1),
        (131, -1),
        (132, -1),
        (133, -1),
        (134, -1),
        (135, -1),
        (7, -1),
    ];

    /// Per-block `sz[0..11]` from the same TR.FRD headers (non-empty = > 0).
    const HILLS_SZ: &[(u16, [u32; 11])] = &[
        (0, [35, 4, 56, 5, 101, 8, 24, 47, 0, 32, 0]),
        (1, [50, 6, 64, 6, 105, 7, 24, 23, 0, 4, 0]),
        (2, [38, 0, 61, 0, 110, 0, 24, 9, 0, 33, 0]),
        (3, [43, 0, 60, 0, 101, 0, 24, 13, 0, 4, 0]),
        (4, [28, 0, 56, 0, 112, 0, 24, 30, 0, 13, 0]),
        (5, [50, 0, 68, 0, 112, 0, 24, 13, 0, 6, 0]),
        (6, [29, 0, 58, 0, 115, 0, 24, 51, 0, 9, 0]),
        (7, [54, 0, 73, 0, 120, 0, 24, 0, 0, 0, 0]),
        (128, [24, 6, 44, 6, 88, 8, 24, 67, 0, 36, 0]),
        (129, [33, 2, 53, 2, 96, 3, 24, 16, 0, 2, 0]),
        (130, [26, 0, 52, 0, 104, 0, 24, 0, 0, 0, 0]),
        (131, [43, 0, 61, 0, 102, 0, 24, 5, 0, 2, 0]),
        (132, [40, 0, 57, 0, 98, 0, 24, 0, 0, 0, 0]),
        (133, [29, 0, 40, 0, 63, 0, 24, 82, 0, 52, 0]),
        (134, [40, 0, 62, 0, 112, 0, 24, 7, 0, 0, 0]),
        (135, [42, 1, 58, 1, 95, 1, 21, 18, 0, 7, 0]),
    ];

    /// Round 566 `NFS4_FRD_SECTOR_LAYER_MASK` matrix: the captured per-block
    /// "nonempty allowed chunk" set that the gate used (REPORT §1).
    const OBSERVED_LAYER_MATRIX: &[(u16, &[u8])] = &[
        (0, &[4, 5, 6, 7, 9]),
        (1, &[4, 5, 6, 7, 9]),
        (2, &[4, 6, 7, 9]),
        (3, &[4, 6, 7, 9]),
        (4, &[4, 6, 7, 9]),
        (5, &[4, 6, 7, 9]),
        (6, &[4, 6, 7, 9]),
        (7, &[4, 6]),
        (130, &[0]),
        (131, &[0, 7, 9]),
        (132, &[0]),
        (133, &[0, 4, 6, 7, 9]),
        (134, &[4, 6, 7]),
        (135, &[4, 5, 6, 7, 9]),
    ];

    #[test]
    fn distance_lod_thresholds_and_mirror_override_match_433890() {
        let (inner2, outer2) = (500.0f32 * 500.0, 500.0f32 * 500.0);
        assert_eq!(distance_lod(0, 0.0, inner2, outer2), 2);
        assert_eq!(distance_lod(0, outer2, inner2, outer2), 2);
        assert_eq!(distance_lod(0, outer2 + 1.0, inner2, outer2), 0);
        // gstatecheck2's 40/80 radii: 2000 is between the two squares -> 1.
        assert_eq!(distance_lod(0, 2000.0, 40.0 * 40.0, 80.0 * 80.0), 1);
        assert_eq!(distance_lod(0, 200.0, 40.0 * 40.0, 80.0 * 80.0), 2);
        assert_eq!(distance_lod(0, 9000.0, 40.0 * 40.0, 80.0 * 80.0), 0);
        assert_eq!(distance_lod(1, 0.0, inner2, outer2), 0);
        // View 1 forces LOD 0 even for an explicit nbdData override (437770).
        assert_eq!(block_lod(1, 2, 0.0, inner2, outer2), Some(0));
        assert_eq!(block_lod(0, 2, 0.0, inner2, outer2), Some(2));
        assert_eq!(block_lod(0, -1, 0.0, inner2, outer2), Some(2));
        assert_eq!(block_lod(0, 3, 0.0, inner2, outer2), None);
    }

    #[test]
    fn static_chunk_call_mask_is_437770s_layer_list() {
        // LOD0 (v50=0): chunks 0,1,7,8,9,10.
        assert_eq!(static_chunk_call_mask(0, true), 0x783);
        // LOD1 (v50=2): chunks 2,3,7,8,9,10.
        assert_eq!(static_chunk_call_mask(2, true), 0x78C);
        // LOD2 (v50=4): chunks 4,5,6,7,8,9,10 (chunk 6 needs v50==4).
        assert_eq!(static_chunk_call_mask(4, true), 0x7F0);
        // 7C4CF8/7C4CFC != 0: chunk 10 is not visited.
        assert_eq!(static_chunk_call_mask(4, false), 0x3F0);
        assert_eq!(static_chunk_call_mask(5, true), 0);
    }

    #[test]
    fn tick451_sector133_rule_reproduces_round566_layer_matrix_for_all_16_candidates() {
        let sz_of = |b: u16| HILLS_SZ.iter().find(|(x, _)| *x == b).unwrap().1;
        let (inner2, outer2) = (500.0f32 * 500.0, 500.0f32 * 500.0);
        // Every candidate is within the 500 m gate, so view0 resolves to LOD2
        // (v50=4) and view1 to LOD0 (v50=0) for all entries with lod == -1.
        let mut predicted: Vec<(u16, Vec<u8>)> = Vec::new();
        for &(block, entry_lod) in SECTOR_133_NBD {
            let mut mask = 0u16;
            if VIEW0_PASS.contains(&block) {
                let lod = block_lod(0, entry_lod, 0.0, inner2, outer2).unwrap();
                mask |= static_chunk_call_mask(static_layer_pair(lod).unwrap(), true);
            }
            if VIEW1_PASS.contains(&block) {
                let lod = block_lod(1, entry_lod, 0.0, inner2, outer2).unwrap();
                mask |= static_chunk_call_mask(static_layer_pair(lod).unwrap(), true);
            }
            let sz = sz_of(block);
            let chunks: Vec<u8> = (0..11u8)
                .filter(|c| mask & (1 << c) != 0 && sz[*c as usize] > 0)
                .collect();
            predicted.push((block, chunks));
        }
        // 128/129 are nbdData candidates that 435280 rejects in both views at
        // tick451: the rule derives the empty set for them, and the captured
        // matrix has no row for them (they never enter the gate body).
        for b in [128u16, 129] {
            let row = predicted.iter().find(|(x, _)| *x == b).unwrap();
            assert!(row.1.is_empty(), "block {b} must not pass either view");
        }
        for &(block, expected) in OBSERVED_LAYER_MATRIX {
            let row = predicted.iter().find(|(x, _)| *x == block).unwrap();
            assert_eq!(row.1, expected, "block {block} layer call set");
        }
    }

    // ---- Round 654: tick451 gate fixtures (TR.FRD HILLS headers + the
    // tick451 camera pose from the Round 507 overlay / best_diagnostic.yaml).
    // Block centres are header +120, bboxes are header +132 (12 floats).

    const TICK451_VIEW_POS: [f32; 3] = [-79.84041595458984, 8.642099380493164, 64.26412963867188];
    const TICK451_RIGHT: [f32; 3] = [
        -0.5862345099449158,
        3.725290298461914e-07,
        -0.8100292682647705,
    ];
    const TICK451_UP: [f32; 3] = [0.1021728515625, 0.991973876953125, -0.073944091796875];
    const TICK451_FORWARD: [f32; 3] = [0.8035888671875, -0.12615966796875, -0.581573486328125];
    const TICK451_BBOX: &[(u16, [f32; 12])] = &[
        (
            0,
            [
                50.907928466796875,
                1.0,
                89.75343322753906,
                -28.493209838867188,
                1.0,
                -14.584518432617188,
                33.78363037109375,
                1.0,
                -61.97718811035156,
                113.18478393554688,
                1.0,
                42.36076354980469,
            ],
        ),
        (
            1,
            [
                62.978759765625,
                2.0,
                36.066558837890625,
                -8.9815673828125,
                2.0,
                -63.588897705078125,
                31.187728881835938,
                2.0,
                -92.59480285644531,
                103.14805603027344,
                2.0,
                7.0606689453125,
            ],
        ),
        (
            2,
            [
                96.87176513671875,
                4.0,
                25.106048583984375,
                23.126739501953125,
                4.0,
                -79.94117736816406,
                57.577362060546875,
                4.0,
                -104.12612915039062,
                131.32240295410156,
                4.0,
                0.9210968017578125,
            ],
        ),
        (
            3,
            [
                118.34765625,
                5.0,
                -11.045135498046875,
                46.09977722167969,
                5.0,
                -107.63703918457031,
                90.20600891113281,
                5.0,
                -140.627197265625,
                162.45388793945312,
                5.0,
                -44.03529357910156,
            ],
        ),
        (
            4,
            [
                152.56246948242188,
                6.0,
                -37.5938720703125,
                67.90133666992188,
                6.0,
                -125.21377563476562,
                105.94863891601562,
                6.0,
                -161.97628784179688,
                190.60977172851562,
                6.0,
                -74.35638427734375,
            ],
        ),
        (
            5,
            [
                184.8441162109375,
                7.0,
                -72.39302062988281,
                85.02391052246094,
                7.0,
                -142.85987854003906,
                117.70399475097656,
                7.0,
                -189.15301513671875,
                217.52420043945312,
                7.0,
                -118.6861572265625,
            ],
        ),
        (
            6,
            [
                230.7808074951172,
                7.0,
                -108.13279724121094,
                97.21987915039062,
                7.0,
                -160.89491271972656,
                120.84367370605469,
                7.0,
                -220.6956787109375,
                254.40460205078125,
                7.0,
                -167.93356323242188,
            ],
        ),
        (
            128,
            [
                -265.9281005859375,
                21.0,
                181.795166015625,
                -315.96630859375,
                21.0,
                51.52259826660156,
                -233.9745330810547,
                21.0,
                20.029220581054688,
                -183.9363250732422,
                21.0,
                150.30178833007812,
            ],
        ),
        (
            129,
            [
                -226.96908569335938,
                20.0,
                169.45010375976562,
                -237.07444763183594,
                20.0,
                64.944091796875,
                -192.4787139892578,
                20.0,
                60.6318359375,
                -182.37335205078125,
                20.0,
                165.13784790039062,
            ],
        ),
        (
            130,
            [
                -186.74623107910156,
                20.0,
                165.5079803466797,
                -194.38833618164062,
                20.0,
                64.46379089355469,
                -146.07919311523438,
                20.0,
                60.81010437011719,
                -138.4370880126953,
                20.0,
                161.8542938232422,
            ],
        ),
        (
            131,
            [
                -139.34596252441406,
                17.0,
                159.80502319335938,
                -165.80838012695312,
                17.0,
                52.95054626464844,
                -112.1756591796875,
                17.0,
                39.66844177246094,
                -85.71324157714844,
                17.0,
                146.52293395996094,
            ],
        ),
        (
            132,
            [
                -88.33906555175781,
                12.0,
                138.82936096191406,
                -141.98492431640625,
                12.0,
                47.63456726074219,
                -108.72319030761719,
                12.0,
                28.068161010742188,
                -55.07733154296875,
                12.0,
                119.26295471191406,
            ],
        ),
        (
            133,
            [
                -32.252288818359375,
                6.0,
                174.83041381835938,
                -157.12921142578125,
                6.0,
                1.7822723388671875,
                -102.3028564453125,
                6.0,
                -37.7821044921875,
                22.57403564453125,
                6.0,
                135.26602172851562,
            ],
        ),
        (
            134,
            [
                -26.7156982421875,
                5.0,
                96.700927734375,
                -91.26922607421875,
                5.0,
                8.327255249023438,
                -56.27906799316406,
                5.0,
                -17.231674194335938,
                8.274444580078125,
                5.0,
                71.14199829101562,
            ],
        ),
        (
            135,
            [
                9.551300048828125,
                3.0,
                89.63407897949219,
                -58.46681213378906,
                3.0,
                0.5380859375,
                -23.084548950195312,
                3.0,
                -26.473602294921875,
                44.933563232421875,
                3.0,
                62.62236022949219,
            ],
        ),
        (
            7,
            [
                253.97177124023438,
                6.0,
                -164.52540588378906,
                105.04026794433594,
                6.0,
                -183.43923950195312,
                112.73048400878906,
                6.0,
                -243.99354553222656,
                261.6619873046875,
                6.0,
                -225.0797119140625,
            ],
        ),
    ];
    const TICK451_CENTRE: &[(u16, [f32; 3])] = &[
        (0, [13.0, 1.0, -7.0]),
        (1, [42.0, 2.0, -29.0]),
        (2, [71.0, 4.0, -52.0]),
        (3, [101.0, 5.0, -73.0]),
        (4, [127.0, 6.0, -98.0]),
        (5, [149.0, 7.0, -129.0]),
        (6, [165.0, 7.0, -162.0]),
        (128, [-243.0, 21.0, 112.0]),
        (129, [-207.0, 20.0, 109.0]),
        (130, [-170.0, 20.0, 107.0]),
        (131, [-133.0, 17.0, 98.0]),
        (132, [-100.0, 12.0, 80.0]),
        (133, [-68.0, 6.0, 56.0]),
        (134, [-42.0, 5.0, 35.0]),
        (135, [-13.0, 3.0, 15.0]),
        (7, [174.0, 6.0, -199.0]),
    ];

    fn tick451_views() -> (SectorView, SectorView) {
        (
            retail_main_view(TICK451_VIEW_POS, TICK451_RIGHT, TICK451_UP, TICK451_FORWARD),
            retail_mirror_view(TICK451_VIEW_POS, TICK451_RIGHT, TICK451_UP, TICK451_FORWARD),
        )
    }

    fn tick451_blocks() -> Vec<Option<SectorBlockGeom>> {
        let mut blocks = vec![None; 136];
        for &(b, bbox) in TICK451_BBOX {
            let centre = TICK451_CENTRE.iter().find(|(x, _)| *x == b).unwrap().1;
            blocks[b as usize] = Some(SectorBlockGeom { centre, bbox });
        }
        blocks
    }

    #[test]
    fn tick451_view_descriptors_match_the_round596_view1_and_round592_view0_captures() {
        let (v0, v1) = tick451_views();
        // Round 592 pairfinal view0 matrix is the same basis; tick451 position
        // only changes the translation (x87 dot product, f64 -> f32).
        assert_eq!(
            v0.matrix,
            [
                -0.5862345099449158,
                0.1021728515625,
                0.8035888671875,
                3.725290298461914e-07,
                0.991973876953125,
                -0.12615966796875,
                -0.8100292682647705,
                -0.073944091796875,
                -0.581573486328125,
            ]
        );
        assert_eq!(
            v0.translation,
            [5.25061559677124, 4.3367390632629395, 102.62346649169922,]
        );
        // Round 596 tick320 view1 blobs (same pose as tick451): basis is
        // (-right, up, -forward) and the translation is computed from it.
        assert_eq!(
            v1.matrix,
            [
                0.5862345099449158,
                0.1021728515625,
                -0.8035888671875,
                -3.725290298461914e-07,
                0.991973876953125,
                0.12615966796875,
                0.8100292682647705,
                -0.073944091796875,
                0.581573486328125,
            ]
        );
        assert_eq!(
            v1.translation,
            [-5.25061559677124, 4.3367390632629395, -102.62346649169922,]
        );
        assert_eq!(
            (v1.min_x, v1.max_x, v1.min_y, v1.max_y),
            (1380.0, 2245.0, 14.0, 311.0)
        );
        assert_eq!(
            (v1.offset_x, v1.offset_y, v1.radius2),
            (1812.5, 162.5, 10000.0)
        );
        assert_eq!((v1.inner2, v1.outer2), (1600.0, 6400.0));
        assert!(v1.mirror && !v0.mirror);
    }

    #[test]
    fn tick451_rule_gate_reproduces_r561_two_view_pass_sets_and_round566_layer_matrix() {
        let (v0, v1) = tick451_views();
        let blocks = tick451_blocks();
        let candidates: Vec<BlockNeighbour> = SECTOR_133_NBD
            .iter()
            .map(|&(block, lod)| BlockNeighbour { block, lod })
            .collect();
        let out = evaluate_sector_rule(&v0, &v1, &candidates, &blocks, true);
        assert_eq!(out.view0_pass, VIEW0_PASS);
        assert_eq!(out.view1_pass, VIEW1_PASS);
        assert_eq!(
            out.allowed_blocks,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 130, 131, 132, 133, 134, 135]
        );
        // The mirror distance gate (100^2) removes 0..7, then 435280 leaves
        // only 130..133: 134/135 reject with clip code 16.
        assert_eq!(out.chunk_mask(0), 0x7F0, "view0 LOD2 chunks 4,5,6,7,8,9,10");
        assert_eq!(out.chunk_mask(130), 0x783, "view1 LOD0 chunks 0,1,7,8,9,10");
        assert_eq!(out.chunk_mask(133), 0x7F3);
        assert_eq!(out.chunk_mask(128), 0);
        assert_eq!(out.chunk_mask(129), 0);
        // Intersect the union call mask with the block's nonempty chunks: the
        // Round 566 captured matrix for all 14 observed blocks.
        let sz_of = |b: u16| HILLS_SZ.iter().find(|(x, _)| *x == b).unwrap().1;
        for b in [128u16, 129] {
            let sz = sz_of(b);
            let chunks: Vec<u8> = (0..11u8)
                .filter(|c| out.chunk_mask(b) & (1 << c) != 0 && sz[*c as usize] > 0)
                .collect();
            assert!(chunks.is_empty(), "block {b} must not pass either view");
        }
        for &(block, expected) in OBSERVED_LAYER_MATRIX {
            let sz = sz_of(block);
            let chunks: Vec<u8> = (0..11u8)
                .filter(|c| out.chunk_mask(block) & (1 << c) != 0 && sz[*c as usize] > 0)
                .collect();
            assert_eq!(chunks, expected, "block {block} layer call set");
        }
    }

    #[test]
    fn tick451_chunk_allowed_covers_every_block_chunk_not_only_quads() {
        let (v0, v1) = tick451_views();
        let blocks = tick451_blocks();
        let candidates: Vec<BlockNeighbour> = SECTOR_133_NBD
            .iter()
            .map(|&(block, lod)| BlockNeighbour { block, lod })
            .collect();
        let out = evaluate_sector_rule(&v0, &v1, &candidates, &blocks, true);
        // view0 LOD2 block: chunk 4 (and its siblings) yes; chunk 2 never called.
        assert!(out.chunk_allowed(0, 4));
        assert!(!out.chunk_allowed(0, 2));
        assert!(!out.chunk_allowed(0, 3));
        // view1-only LOD0 block: chunk 0 is called, chunk 4 is not.
        assert!(out.chunk_allowed(130, 0));
        assert!(!out.chunk_allowed(130, 4));
        // block 133 is visited by both views: union includes 0,1 and 4..10.
        assert!(out.chunk_allowed(133, 0));
        assert!(out.chunk_allowed(133, 4));
        assert!(!out.chunk_allowed(133, 2));
        // Blocks outside the sector's nbdData candidate table (e.g. 11..19,
        // 128/129) are never visited by 437770: no chunk may be submitted.
        for b in [11u16, 12, 13, 15, 16, 17, 18, 19, 128, 129] {
            for c in 0..=10u8 {
                assert!(!out.chunk_allowed(b, c), "block {b} chunk {c}");
            }
        }
    }

    #[test]
    fn tick451_state_guard_rejects_any_other_camera_vroad_or_sector() {
        let cands: Vec<BlockNeighbour> = SECTOR_133_NBD
            .iter()
            .map(|&(block, lod)| BlockNeighbour { block, lod })
            .collect();
        let ok = |pos: [f32; 3], node: usize, samples: usize, sector: u16, c: &[BlockNeighbour]| {
            is_tick451_state(
                pos,
                TICK451_RIGHT,
                TICK451_UP,
                TICK451_FORWARD,
                node,
                samples,
                sector,
                c,
            )
        };
        assert!(ok(
            TICK451_POSITION,
            TICK451_VROAD_NODE,
            TICK451_VROAD_SAMPLES,
            TICK451_SECTOR,
            &cands
        ));
        let mut pos = TICK451_POSITION;
        pos[0] += 0.01;
        assert!(!ok(pos, 1065, 1087, 133, &cands));
        assert!(!ok(TICK451_POSITION, 1064, 1087, 133, &cands));
        assert!(!ok(TICK451_POSITION, 1065, 1086, 133, &cands));
        assert!(!ok(TICK451_POSITION, 1065, 1087, 132, &cands));
        let mut other = cands.clone();
        other[1].lod = 1;
        assert!(!ok(TICK451_POSITION, 1065, 1087, 133, &other));
    }

    // ---- Round 656: global view settings + general camera-state descriptors ----

    #[test]
    fn retail_view_settings_default_reproduce_the_tick451_thresholds() {
        let s = RetailViewSettings::default();
        assert_eq!(s.main_thresholds(), (500.0, 500.0, 500.0));
        assert_eq!(s.mirror_thresholds(), (100.0, 40.0, 80.0));
        assert!(s.chunk10_enabled);
        // `sub_438250`: `v14 = clamp(7C3D3C - 1, 0, 2)` indexes the 16.16
        // table (`unk_5B03A0..A8 = 1.0 / 0.55 / 0.40` when 7C4CF8 == 0), so
        // levels 0 and 1 use factor 1.0 and levels 2 / 3 use 0.55 / 0.40.
        let s1 = RetailViewSettings {
            detail_level: 2,
            ..s
        };
        let (r, i, o) = s1.main_thresholds();
        assert!((r - 500.0 * 36044.0 / 65536.0).abs() < 1e-3);
        assert!((i - 110.0 * 36044.0 / 65536.0).abs() < 1e-3);
        assert!((o - 150.0 * 36044.0 / 65536.0).abs() < 1e-3);
        // The mirror record keeps its `sub_438C30` case-3 values.
        assert_eq!(s1.mirror_thresholds(), (100.0, 40.0, 80.0));
        // dword_7C4BEC == 1: both records share 440/60/92, collapsed to the
        // radius at detail level 0.
        let shared0 = RetailViewSettings {
            shared_lod_thresholds: true,
            ..s
        };
        assert_eq!(shared0.main_thresholds(), (440.0, 440.0, 440.0));
        assert_eq!(shared0.mirror_thresholds(), (440.0, 440.0, 440.0));
        // unk_5B0394..9C (dword_7C4CF8 != 0) = 0.75 / 0.41 / 0.30.
        let alt = RetailViewSettings {
            detail_level: 2,
            alt_detail_table: true,
            ..s
        };
        let (r, _, _) = alt.main_thresholds();
        assert!((r - 500.0 * 26869.0 / 65536.0).abs() < 1e-3);
    }

    #[test]
    fn tick451_viewports_are_the_4k_instance_of_the_frame_formulas() {
        let fov = 73.47985f32.to_radians();
        let m = SectorViewport::main_for_frame(3840.0, 2160.0, fov);
        assert_eq!(
            (m.min_x, m.max_x, m.min_y, m.max_y, m.offset_x, m.offset_y),
            (0.0, 3840.0, 120.0, 2040.0, 1920.0, 1020.0)
        );
        assert!((m.proj_h - PROJ_H).abs() < 1e-2);
        assert_eq!(m.proj_v, -m.proj_h);
        let r = SectorViewport::mirror_for_frame(3840.0, 2160.0, fov);
        assert_eq!(r.min_x, 1380.0);
        assert_eq!(r.max_x, 2245.0);
        assert!((r.min_y - 14.0).abs() < 1e-3);
        assert!((r.max_y - 311.0).abs() < 1e-3);
        assert_eq!(r.offset_x, 1812.5);
        assert!((r.offset_y - 162.5).abs() < 1e-3);
    }

    #[test]
    fn tick451_pass_sets_survive_engine_state_viewports() {
        // The gate's logical viewport is 960x540 -> 4:3 720x540, with the
        // countdown camera's vertical fov 73.47985 deg.  The descriptors are
        // built from that state (guard [0,W]x[H/18,17H/18], centre (W/2,H/2),
        // proj = 0.5 H / tan(fov_y/2)) instead of the 4K fixture numbers.
        let fov = 73.47985f32.to_radians();
        let setting = RetailViewSettings::default();
        let v0 = main_view_with_viewport(
            TICK451_VIEW_POS,
            TICK451_RIGHT,
            TICK451_UP,
            TICK451_FORWARD,
            SectorViewport::main_for_frame(720.0, 540.0, fov),
            setting,
        );
        let v1 = mirror_view_with_viewport(
            TICK451_VIEW_POS,
            TICK451_RIGHT,
            TICK451_UP,
            TICK451_FORWARD,
            SectorViewport::mirror_for_frame(720.0, 540.0, fov),
            setting,
        );
        assert_eq!((v0.min_y, v0.max_y), (30.0, 510.0));
        assert_eq!((v0.offset_x, v0.offset_y), (360.0, 255.0));
        let proj = 0.5 * 540.0 / (0.5 * fov).tan();
        assert!((v0.proj_h - proj).abs() < 1e-3);
        assert_eq!(v0.proj_v, -v0.proj_h);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(close(v1.min_x, 258.75) && close(v1.max_x, 420.9375));
        assert!(close(v1.min_y, 3.5) && close(v1.max_y, 77.75));
        let blocks = tick451_blocks();
        let candidates: Vec<BlockNeighbour> = SECTOR_133_NBD
            .iter()
            .map(|&(block, lod)| BlockNeighbour { block, lod })
            .collect();
        let out = evaluate_sector_rule(&v0, &v1, &candidates, &blocks, true);
        assert_eq!(out.view0_pass, VIEW0_PASS);
        assert_eq!(out.view1_pass, VIEW1_PASS);
        assert_eq!(out.chunk_mask(0), 0x7F0);
        assert_eq!(out.chunk_mask(130), 0x783);
        assert_eq!(out.chunk_mask(133), 0x7F3);
    }

    #[test]
    fn arbitrary_camera_state_is_evaluated_without_the_tick451_fixture_gate() {
        // Same sector data, camera yaw + 0.4 rad.  The old state-equality
        // guard (`is_tick451_state`) would return None; the generalized rule
        // evaluates the pose directly and yields the rotated PASS set (block
        // 132 enters view0, 133 stays).
        let yaw = 0.94432752_f64 + 0.4;
        let pitch = -0.12649675_f64;
        let (sy, cy) = yaw.sin_cos();
        let (sp, cp) = pitch.sin_cos();
        let forward = [sy * cp, sp, -cy * cp];
        let re = [cy, 0.0, sy];
        let right = [-re[0], -re[1], -re[2]];
        let up = [
            re[1] * forward[2] - re[2] * forward[1],
            re[2] * forward[0] - re[0] * forward[2],
            re[0] * forward[1] - re[1] * forward[0],
        ];
        let forward = [forward[0] as f32, forward[1] as f32, forward[2] as f32];
        let right = [right[0] as f32, right[1] as f32, right[2] as f32];
        let up = [up[0] as f32, up[1] as f32, up[2] as f32];
        let fov = 73.47985f32.to_radians();
        let setting = RetailViewSettings::default();
        let v0 = main_view_with_viewport(
            TICK451_VIEW_POS,
            right,
            up,
            forward,
            SectorViewport::main_for_frame(720.0, 540.0, fov),
            setting,
        );
        let v1 = mirror_view_with_viewport(
            TICK451_VIEW_POS,
            right,
            up,
            forward,
            SectorViewport::mirror_for_frame(720.0, 540.0, fov),
            setting,
        );
        let blocks = tick451_blocks();
        let candidates: Vec<BlockNeighbour> = SECTOR_133_NBD
            .iter()
            .map(|&(block, lod)| BlockNeighbour { block, lod })
            .collect();
        let out = evaluate_sector_rule(&v0, &v1, &candidates, &blocks, true);
        assert_ne!(out.view0_pass, VIEW0_PASS);
        assert_eq!(
            out.view0_pass,
            vec![0, 1, 2, 3, 4, 5, 6, 7, 132, 133, 134, 135]
        );
        assert_eq!(out.view1_pass, VIEW1_PASS);
        let cands: Vec<BlockNeighbour> = candidates.clone();
        assert!(!is_tick451_state(
            TICK451_VIEW_POS,
            right,
            up,
            forward,
            1065,
            1087,
            133,
            &cands
        ));
    }

    /// Round744: the viewport's projection scale must use the same
    /// `sub_453F10` double `tan`/divide as `RetailView::from_camera`; the old
    /// all-f32 expression rounded the tick451 4K scale one ULP high.
    #[test]
    fn round744_sector_viewport_projection_matches_the_retail_f64_tan() {
        let fov = 73.47985f32.to_radians();
        let m = SectorViewport::main_for_frame(3840.0, 2160.0, fov);
        assert_eq!(m.proj_h.to_bits(), 0x44B4_DA6E);
        assert_eq!(m.proj_v.to_bits(), 0xC4B4_DA6E);
        let r = SectorViewport::mirror_for_frame(3840.0, 2160.0, fov);
        assert_eq!(r.proj_h, m.proj_h);
        assert_eq!(r.proj_v, m.proj_v);
    }
}
