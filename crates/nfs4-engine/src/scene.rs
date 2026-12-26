//! Scene representation used by the rebuilt engine.
//!
//! A scene is a set of textured triangle batches plus world-space vertices.
//! The renderer is a THRASH-compatible CPU-transform pipeline (exactly like the
//! original game): every frame the engine transforms world vertices into
//! screen-space `Rvx` vertices and submits them to the driver.

use glam::{Mat4, Vec3};
use nfs4_gfx::thrash::Rvx;

#[derive(Debug, Clone, Copy)]
pub struct SceneVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub uv: [f32; 2],
    pub color: u32,
    /// Camera-facing foliage billboard (None for normal geometry).
    pub billboard: Option<Billboard>,
    /// Skip scene lighting (painted road markings etc.).
    pub unlit: bool,
    /// Round 662: retail kind-4 object quad (`sub_436A20` kind4 state -1 ->
    /// `sub_53A0A0`): raw local FRD vertex and object origin (obj.position).
    /// Only kind-4 objects with <= 20 vertices carry this; the retail path
    /// transforms the object origin and the local vertex separately.
    pub retail_object_local: Option<[f32; 3]>,
    pub retail_object_origin: Option<[f32; 3]>,
    /// Round 671: slot-11 FCE shadow-box vertices (`sub_509BE0`).  That
    /// routine stages its inline view transform through an f32 store before
    /// adding the view translation, so these vertices must not use the
    /// single-expression `sub_454100` `camera_space` path.
    pub retail_shadow_view: bool,
}

/// Billboard quad description; `corner` is 0=BL, 1=BR, 2=TR, 3=TL.
#[derive(Debug, Clone, Copy)]
pub struct Billboard {
    pub center: Vec3,
    pub half_w: f32,
    pub half_h: f32,
    pub corner: u8,
    /// Extra rotation (radians) added to the camera-facing right vector around
    /// Y. Zero keeps the original foliage-billboard behaviour; retail TRF
    /// cards preserve the baked yaw of their local quad.
    pub yaw: f32,
    /// Round 660: raw local vertex and object origin for the retail
    /// XObjChunk-2 kind-2 billboard (`sub_436A20` type 2 -> `sub_53A0A0`).
    /// Only TRF/LMP carry these; foliage cards keep the `position` path.
    pub retail_local: Option<[f32; 3]>,
    pub retail_origin: Option<[f32; 3]>,
}

/// Environment-derived scene tuning read once per transform call instead of
/// once per vertex.  Values are identical to the historical `env::var` reads;
/// env changes between calls are still observed (important for A/B tests).
#[derive(Debug, Clone, Copy)]
pub(crate) struct SceneEnv {
    tree_scale: f32,
    no_billboard: bool,
    ignore_shading: bool,
    spec_k: f32,
    spec_pow: f32,
    road_sheen: f32,
    tun_soffit: f32,
    tun_wall: f32,
    tun_floor: f32,
    pub(crate) car_fill: f32,
}

fn env_f32(name: &str, default: f32) -> f32 {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

impl SceneEnv {
    pub(crate) fn from_env() -> Self {
        Self {
            tree_scale: env_f32("NFS4_TREE_SCALE", 1.0),
            no_billboard: std::env::var("NFS4_NO_BILLBOARD").is_ok(),
            ignore_shading: std::env::var("NFS4_IGNORE_SHADING").is_ok(),
            spec_k: env_f32("NFS4_SPEC_K", 0.0),
            spec_pow: env_f32("NFS4_SPEC_POW", 8.0),
            road_sheen: env_f32("NFS4_ROAD_SHEEN", 0.0),
            tun_soffit: env_f32("NFS4_TUN_SOFFIT", 0.75),
            tun_wall: env_f32("NFS4_TUN_WALL", 2.2),
            tun_floor: env_f32("NFS4_TUN_FLOOR", 2.4),
            car_fill: env_f32("NFS4_CAR_FILL", 0.0),
        }
    }
}

impl Billboard {
    #[allow(dead_code)] // retained per-billboard API; hot path uses position_with_scale
    fn position(&self, camera: Vec3) -> Vec3 {
        self.position_with_scale(camera, SceneEnv::from_env().tree_scale)
    }

    fn position_with_scale(&self, camera: Vec3, k: f32) -> Vec3 {
        let mut dir = self.center - camera;
        dir.y = 0.0;
        let dir = dir.normalize_or_zero();
        let right = Vec3::Y.cross(dir).normalize_or_zero();
        let axis = right * self.yaw.cos() + dir * self.yaw.sin();
        let sx = if self.corner == 0 || self.corner == 3 {
            -1.0
        } else {
            1.0
        };
        let sy = if self.corner < 2 { -1.0 } else { 1.0 };
        // Foliage cards are authored per texture sheet; the reference's trees
        // read taller/wider than nominal, so a global multiplier is exposed
        // for A/B (NFS4_TREE_SCALE), hoisted once per transform call by the caller.
        self.center + axis * (self.half_w * sx * k) + Vec3::Y * (self.half_h * sy * k)
    }
}

#[derive(Debug, Clone)]
pub struct Batch {
    /// Texture key resolved by the engine's texture cache (asset name).
    pub texture: String,
    /// Indices into the scene's global vertex array.
    pub indices: Vec<u32>,
    /// Road-marking decal (ZR* except ZR01) routing tag.  Round740: retail's
    /// push-constant `depthBiasRaw` is 0 for the tick640 ZR05 batch (ev600),
    /// so the scene loop no longer applies a state-24 NDC bias for it.
    pub decal: bool,
    /// Foliage/prop batch: enable alpha-test cutout.
    pub alpha_test: bool,
    /// World-space centre of the batch (distance culling).
    pub center: Vec3,
    /// Never distance-cull this batch (road markings span the whole track, so a
    /// single centre would be far from any camera).
    pub no_cull: bool,
    /// Retail XObjChunk-2 static billboard card (TRF1/TRF2): must not be
    /// dropped by the near-distance TRB/TRF backdrop filter.
    pub object_billboard: bool,
    /// Round 654: source FRD block of an object-billboard batch (provenance
    /// for the default static-sector rule).  `None` for non-billboard/global.
    pub object_block_idx: Option<u16>,
    /// 0 = always, 1 = low-detail (chunk 2), 2 = high-detail (chunk 4).
    pub lod: u8,
    /// Chunk-6 ground-detail overlay (alpha-blended colour patch).
    pub overlay: bool,
    /// Round 703: retail tick-driven texture animation (`sub_434690`).  The
    /// draw loop resolves the frame from `sim_clock.ticks()`:
    /// `content = raw + (tick / (animflags>>3)) % (animflags&7)`.
    pub anim: Option<nfs4_assets::track::TextureAnim>,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<SceneVertex>,
    pub batches: Vec<Batch>,
    /// Round 655: per-vertex `(block_idx, chunk)` provenance of ordinary FRD
    /// block polygons (`u16::MAX` = no block provenance).  Parallel to
    /// `vertices`; shorter/empty for scenes without track provenance.
    /// Round 737: when `block_idx == u16::MAX` the chunk byte is the retail
    /// depth-list layer (`7 + object_chunk` for block objects, 9 for the
    /// global object arrays) so the record bucket sort can recover `a2`.
    pub static_poly_sources: Vec<(u16, u8)>,
}

impl Mesh {
    pub fn append(&mut self, other: &Mesh) {
        let base = self.vertices.len() as u32;
        if self.static_poly_sources.len() < base as usize {
            self.static_poly_sources
                .resize(base as usize, (u16::MAX, 0));
        }
        self.vertices.extend_from_slice(&other.vertices);
        self.static_poly_sources
            .extend_from_slice(&other.static_poly_sources);
        if self.static_poly_sources.len() < self.vertices.len() {
            self.static_poly_sources
                .resize(self.vertices.len(), (u16::MAX, 0));
        }
        for b in &other.batches {
            self.batches.push(Batch {
                texture: b.texture.clone(),
                indices: b.indices.iter().map(|i| i + base).collect(),
                decal: b.decal,
                alpha_test: b.alpha_test,
                center: b.center,
                lod: b.lod,
                overlay: b.overlay,
                no_cull: b.no_cull,
                object_billboard: b.object_billboard,
                object_block_idx: b.object_block_idx,
                anim: b.anim,
            });
        }
    }

    /// Transform all vertices with `view_projection` into THRASH vertices,
    /// optionally blending the vertex colour towards a fog colour by distance.
    #[allow(clippy::too_many_arguments)]
    pub fn transform_into(
        &self,
        vp: &Mat4,
        width: f32,
        height: f32,
        fog: Option<Fog>,
        lighting: Option<Lighting>,
        camera: Vec3,
        billboards: bool,
        out: &mut Vec<Rvx>,
    ) {
        self.transform_into_with(
            fog,
            lighting,
            camera,
            billboards,
            out,
            |world, color, uv| {
                Rvx::from_clip(*vp * world.extend(1.0), width, height, color, uv[0], uv[1])
            },
        );
    }

    /// Round 657: retail `sub_454100` world→camera affine, as called by
    /// `sub_437770` for the static track chunks. The original accumulates the
    /// 3x3 dot product in x87 double and adds the view-context translation
    /// (itself `f32(-dot64(position, basis))`, `sub_43C1C0`) before a single
    /// f32 store. This is NOT the f32 `view_projection` matrix multiply: the
    /// legacy `transform_into` path is kept for the mirror and debug views.
    #[allow(clippy::too_many_arguments)]
    pub fn transform_into_retail(
        &self,
        view: &crate::projection::RetailView,
        fog: Option<Fog>,
        lighting: Option<Lighting>,
        camera: Vec3,
        billboards: bool,
        out: &mut Vec<Rvx>,
    ) {
        out.reserve(self.vertices.len());
        let retail_billboard = crate::projection::retail_billboard_enabled();
        let kind4_separated = crate::projection::retail_kind4_separated_enabled();
        let env = SceneEnv::from_env();
        for v in &self.vertices {
            let bb = billboards && !env.no_billboard;
            let world = match (bb, v.billboard) {
                (true, Some(b)) => b.position_with_scale(camera, env.tree_scale),
                _ => v.position,
            };
            let color = self.shaded_color(v, world, fog, lighting, camera, &env);
            if v.retail_shadow_view {
                let cam = view.retail_shadow_camera_space(world);
                out.push(view.project_camera_rvx(cam, color, v.uv[0], v.uv[1]));
                continue;
            }
            if kind4_separated {
                if let (Some(local), Some(origin)) = (v.retail_object_local, v.retail_object_origin)
                {
                    let cam = view.retail_object_camera_space(origin, local);
                    out.push(view.project_camera_rvx(cam, color, v.uv[0], v.uv[1]));
                    continue;
                }
            }
            if retail_billboard && bb {
                if let Some(b) = v.billboard {
                    if let (Some(local), Some(origin)) = (b.retail_local, b.retail_origin) {
                        let cam = view.retail_billboard_camera_space(origin, local, camera);
                        out.push(view.project_camera_rvx(cam, color, v.uv[0], v.uv[1]));
                        continue;
                    }
                }
            }
            out.push(view.project_rvx(world, color, v.uv[0], v.uv[1]));
        }
    }

    /// Round 660: the lighting/fog colour stage, shared by the legacy and the
    /// retail transform paths (unchanged from the previous inline block).
    fn shaded_color(
        &self,
        v: &SceneVertex,
        world: Vec3,
        fog: Option<Fog>,
        lighting: Option<Lighting>,
        camera: Vec3,
        env: &SceneEnv,
    ) -> u32 {
        let mut color = v.color;
        if let Some(l) = lighting.filter(|_| !v.unlit) {
            // Backdrop geometry (the HZ horizon sheets) is a flat colour sheet
            // that retail draws without the baked shading, so its vertex colour
            // would otherwise darken it into the hillside.
            let base = if v.unlit || env.ignore_shading || l.flat {
                0xFFFF_FFFF
            } else {
                color
            };
            let mut shade = l.shade_with_env(v.normal, env);
            let spec = l.specular_with_env(v.normal, camera - world, env);
            for (i, s) in spec.iter().enumerate() {
                shade[i] += s;
            }
            if l.tunnel {
                // Position-based fill: road under the camera gets some light
                // back, the soffit above goes dark, walls sit in between.
                let dy = v.position.y - camera.y;
                let f = if dy > 1.6 {
                    0.55
                } else if dy < -0.6 {
                    3.6
                } else {
                    4.6
                };
                for c in shade.iter_mut() {
                    *c = (*c * f).min(3.0);
                }
            }
            color = modulate_shade(base, shade);
        }
        if let Some(f) = fog {
            let d = (world - f.camera).length();
            let t = f.factor(d);
            if t > 0.0 {
                color = lerp_color(color, f.color, t);
            }
        }
        color
    }

    #[allow(clippy::too_many_arguments)]
    fn transform_into_with<F>(
        &self,
        fog: Option<Fog>,
        lighting: Option<Lighting>,
        camera: Vec3,
        billboards: bool,
        out: &mut Vec<Rvx>,
        mut make_rvx: F,
    ) where
        F: FnMut(Vec3, u32, [f32; 2]) -> Rvx,
    {
        out.reserve(self.vertices.len());
        let env = SceneEnv::from_env();
        for v in &self.vertices {
            let bb = billboards && !env.no_billboard;
            let world = match (bb, v.billboard) {
                (true, Some(b)) => b.position_with_scale(camera, env.tree_scale),
                _ => v.position,
            };
            let color = self.shaded_color(v, world, fog, lighting, camera, &env);
            out.push(make_rvx(world, color, v.uv));
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.batches.iter().map(|b| b.indices.len() / 3).sum()
    }
}

/// Reconstruct homogeneous clip-space coordinates from a THRASH `Rvx`.
///
/// `Rvx::from_clip` stored ndc = clip.xyz / clip.w, rhw = 1/clip.w and
/// screen = (ndc*0.5+0.5)*size; this is the exact inverse.
fn rvx_to_clip(v: &Rvx, width: f32, height: f32) -> [f32; 4] {
    if v.rhw.abs() < 1e-20 {
        // from_clip's degenerate fallback (x=0,y=0,z=1,rhw=0): no finite w.
        return [0.0, 0.0, 0.0, 0.0];
    }
    let w = 1.0 / v.rhw;
    [
        (v.x / width * 2.0 - 1.0) * w,
        (v.y / height * 2.0 - 1.0) * w,
        v.z * w,
        w,
    ]
}

fn clip_plane(p: usize, c: &[f32; 4]) -> f32 {
    // pairfinal `sub_453FB0` / projection constants: after the principal-point
    // shift the retail vertical window is y in [120, 2040] at 2160p, i.e.
    // |ndc.y| <= 8/9. Horizontal clipping stays at |ndc.x| <= 1.
    const Y_RECIP: f32 = 1.0 / crate::projection::RETAIL_CLIP_NDC_Y_LIMIT;
    match p {
        0 => c[2],                  // z >= 0 (near)
        1 => c[3] - c[2],           // w - z >= 0 (far)
        2 => c[3] + c[0],           // w + x >= 0
        3 => c[3] - c[0],           // w - x >= 0
        4 => c[3] + c[1] * Y_RECIP, // 8/9*w + y >= 0
        _ => c[3] - c[1] * Y_RECIP, // 8/9*w - y >= 0
    }
}

/// Clip-space vertex: clip xyz/w + the linearly interpolated Rvx attributes.
#[derive(Clone, Copy)]
struct ClipVertex {
    c: [f32; 4],
    color: u32,
    specular: u32,
    u: f32,
    v: f32,
}

fn from_rvx(r: &Rvx, width: f32, height: f32) -> ClipVertex {
    ClipVertex {
        c: rvx_to_clip(r, width, height),
        color: r.color,
        specular: r.specular,
        u: r.u,
        v: r.v,
    }
}

fn to_rvx(v: &ClipVertex, width: f32, height: f32, retail_depth: bool) -> Rvx {
    let w = v.c[3];
    let inv = 1.0 / w;
    let ndc = [v.c[0] * inv, v.c[1] * inv, v.c[2] * inv];
    // Retail sub_4584F0 applies the depth remap *after* clipping, on the final
    // rhw: `z = 0.2f + 0.8f * (1 - rhw)` (same two-step f32 order as
    // `sub_456C00`/`sub_511120`).  The engine already remapped z in
    // `Rvx::from_clip`, so feeding that z through the clip round-trip made
    // clipped vertices diverge from the memorised oracle at the last ULP.
    let z = if retail_depth {
        nfs4_gfx::thrash::retail_depth_from_rhw(inv)
    } else {
        ndc[2]
    };
    Rvx::new(
        (ndc[0] * 0.5 + 0.5) * width,
        (0.5 + ndc[1] * 0.5) * height,
        z,
        inv,
        v.color,
        v.u,
        v.v,
    )
}

fn lerp_clip(a: &ClipVertex, b: &ClipVertex, t: f32) -> ClipVertex {
    let mut c = [0.0f32; 4];
    for i in 0..4 {
        c[i] = a.c[i] + (b.c[i] - a.c[i]) * t;
    }
    // Round 318: retail's clipped Rvx colour is the *screen-space* linear
    // interpolation between the two source vertices, not the homogeneous
    // clip-space one.  Journal draw1177's clipped vertex has colour 0xFF6F76B7
    // = lerp_screen(0xFF414683, 0xFF8D95D9, 0.6058); interpolating the same
    // edge with the clip-space t=0.8897 produces 0xFF858CD0 (observed in the
    // engine trace).  UV still uses clip-space t (journal uv 0.8896 matches
    // clip t), which is why only the colour/specular parameter is converted.
    // s = t*w_b / ((1-t)*w_a + t*w_b) is the projected screen parameter.
    let wa = a.c[3];
    let wb = b.c[3];
    let denom = (1.0 - t) * wa + t * wb;
    let s = if denom.abs() > 1e-20 {
        (t * wb / denom).clamp(0.0, 1.0)
    } else {
        t
    };
    let lerp_u32 = |x: u32, y: u32| -> u32 {
        let mut out = 0u32;
        for sh in [0u32, 8, 16, 24] {
            let cx = ((x >> sh) & 0xFF) as f32;
            let cy = ((y >> sh) & 0xFF) as f32;
            out |= ((cx + (cy - cx) * s).round().clamp(0.0, 255.0) as u32) << sh;
        }
        out
    };
    ClipVertex {
        c,
        color: lerp_u32(a.color, b.color),
        specular: lerp_u32(a.specular, b.specular),
        u: a.u + (b.u - a.u) * t,
        v: a.v + (b.v - a.v) * t,
    }
}

/// Clip one screen-space Rvx triangle against the homogeneous retail frustum
/// (Vulkan depth 0..1, x within +-w, y within +-8/9*w after the principal-point
/// shift), Sutherland-Hodgman in clip space.
///
/// The retail game submits **post-clip** Rvx to THRASH: every scene vertex in
/// the pairfinal journal is inside x in [0,3840], y in [120,2040], z in [0,1)
/// (the journal also contains screen-space sky/HUD draws, which do not go
/// through this scene clipping helper).
/// Our GPU pass cannot do that clipping itself because `thrash.wgsl` clamps z
/// to [0,1] (needed for the driver's clamped-z contract), so we clip here
/// before the THRASH upload. Returns 0, 3, 4 or 5 vertices (convex polygon);
/// the caller fan-triangulates. An empty result means the triangle is outside.
fn clip_rvx_triangle_impl(
    a: &Rvx,
    b: &Rvx,
    c: &Rvx,
    width: f32,
    height: f32,
    reverse_start: bool,
    retail_depth: bool,
) -> Vec<Rvx> {
    let seed = from_rvx(a, width, height);
    let mut poly = [seed; 16];
    poly[1] = from_rvx(b, width, height);
    poly[2] = from_rvx(c, width, height);
    let mut len = 3usize;
    let mut scratch = [seed; 16];
    // Retail's branch flag order (sub_4584F0): z-near (0x10), upper y
    // (0x4), lower y (0x8), lower x (0x1), upper x (0x2).  The explicit
    // far-plane pass is kept last for the debug-order experiment.
    let plane_order: [usize; 6] = if reverse_start {
        [0, 5, 4, 2, 3, 1]
    } else {
        [0, 1, 2, 3, 4, 5]
    };
    for plane in plane_order {
        let n = len;
        if reverse_start && !(0..n).any(|i| clip_plane(plane, &poly[i].c) < 0.0) {
            // Retail sub_4584F0 only enters a plane's clipping loop when at
            // least one current vertex carries that plane's outside flag.
            // All-inside planes therefore keep the array order untouched.
            continue;
        }
        let mut m = 0usize;
        for step in 0..n {
            // Retail sub_4584F0 starts each plane's edge walk at the current
            // array's last vertex (cur=v[n-1], next=v[0]) rather than at 0.
            let i = if reverse_start {
                (n - 1 + step) % n
            } else {
                step
            };
            let cur = poly[i];
            let next = poly[(i + 1) % n];
            let dc = clip_plane(plane, &cur.c);
            let dn = clip_plane(plane, &next.c);
            if dc >= 0.0 {
                debug_assert!(m < scratch.len());
                scratch[m] = cur;
                m += 1;
                if dn < 0.0 {
                    let t = dc / (dc - dn);
                    debug_assert!(m < scratch.len());
                    scratch[m] = lerp_clip(&cur, &next, t);
                    m += 1;
                }
            } else if dn >= 0.0 {
                let t = dc / (dc - dn);
                debug_assert!(m < scratch.len());
                scratch[m] = lerp_clip(&cur, &next, t);
                m += 1;
            }
        }
        len = m;
        if len < 3 {
            return Vec::new();
        }
        poly[..len].copy_from_slice(&scratch[..len]);
    }
    let mut out = Vec::with_capacity(len);
    for v in &poly[..len] {
        out.push(to_rvx(v, width, height, retail_depth));
    }
    out
}

/// Retail `sub_4584F0` clip vertex.  The function works on the pre-clip
/// screen-space layout: `x,y` are pixels, `+8` holds the reciprocal of the
/// output `rhw` (`+12`) at entry (sub_4584F0 immediately replaces it with
/// its reciprocal, which is exactly `rhw`, so after entry both words carry the
/// same value), the colour is at `+16`, the clip flag byte at `+20`, and the
/// UV words at `+24`/`+28` are **premultiplied by rhw** at entry.
#[derive(Clone, Copy)]
struct RetailScreenVertex {
    x: f32,
    y: f32,
    /// `+8`, after the entry reciprocal: the clip-space rhw used by the
    /// depth plane (and set to the limit `1.0` by it).
    z_slot: f32,
    /// `+12`, the rhw written to the output Rvx.
    rhw: f32,
    color: u32,
    /// Round 662: `sub_456C00` keeps the four colour channels as **floats**
    /// across every plane (`+20/+24/+28/+32` of its 36-byte record) and only
    /// packs them once at the end (`fistp` -> byte at 0x457dd2..0x457e1a).
    /// `sub_4584F0` instead interpolates integer bytes per plane.  When the
    /// inline (456C00) arithmetic is active these float channels are used;
    /// `color` above stays the integer/4584F0 value.
    color_f: [f32; 4],
    /// `+24` = u * rhw.
    u: f32,
    /// `+28` = v * rhw.
    v: f32,
    flags: u8,
}

/// `sub_453FB0` flag byte, minus the `0x10` word: the x/y order and bounds
/// are the shared `sub_453E60` rectangle (`680F78/7C`, `680F80/84`).
/// On the 960x540 main view that is x in [0,960] and y in [30,510]
/// (`sub_51A120` turns the integer viewport into the float clip bounds; at
/// 2160p the dumps show 120/2040).
fn retail_screen_flags(x: f32, y: f32, width: f32, height: f32) -> u8 {
    let ymin = height / 18.0;
    let ymax = height - ymin;
    let mut f = 0u8;
    if y < ymin {
        f |= 8;
    } else if y > ymax {
        f |= 4;
    }
    if x < 0.0 {
        f |= 1;
    } else if x > width {
        f |= 2;
    }
    f
}

fn retail_screen_input(r: &Rvx, width: f32, height: f32) -> RetailScreenVertex {
    let flags = if r.rhw < 0.0 || r.rhw >= 1.0 {
        // sub_453FB0: `v < 0 || v >= dword_680F94` (680F94 = the 1.0 near limit).
        0x10
    } else {
        retail_screen_flags(r.x, r.y, width, height)
    };
    RetailScreenVertex {
        x: r.x,
        y: r.y,
        z_slot: r.rhw,
        rhw: r.rhw,
        color: r.color,
        color_f: retail_screen_color_channels(r.color),
        u: r.u * r.rhw,
        v: r.v * r.rhw,
        flags,
    }
}

/// One interpolated word of `sub_456C00` (`sub_454CD0`): the expression
/// `a - (a - b) * t` is evaluated inline in x87; the difference is NOT stored
/// as f32 first (unlike `sub_4584F0`, whose disassembly has an explicit
/// `fstp`/`fld` f32 diff at 0x458b93..0x458b97).  
///
/// Round 661: after the `sub_453F10` h/v fix the only clipped rhw/z misses
/// left were 9 rhw + 5 z from SHDD batch 491 tri 4 and ZR01 batch 836 tris
/// 4..7; all nine match v4 exactly with this inline-diff arithmetic and none
/// of the other clipped vertices regress (gate: rhw 19639 -> 19648,
/// z 19648 -> 19653, P328 unchanged).  Which batches the caller sends to
/// `sub_456C00` (its `v11 & 0x20` node flag) is still unmapped in the engine,
/// so the inline form is applied to every screen clip for now.
#[inline]
fn retail_screen_lerp_nodiff_f32(a: f32, b: f32, t: f32) -> f32 {
    (a as f64 - (a as f64 - b as f64) * t as f64) as f32
}

/// `sub_4584F0` form: the difference is rounded to f32 first, then the
/// product/subtraction stay in x87 (emulated in f64) and round once on store.
#[inline]
fn retail_screen_lerp_diff_f32(a: f32, b: f32, t: f32) -> f32 {
    let d = (a as f64 - b as f64) as f32;
    (a as f64 - d as f64 * t as f64) as f32
}

#[inline]
fn retail_screen_lerp(a: f32, b: f32, t: f32) -> f32 {
    if crate::projection::retail_clip_nodiff_enabled() {
        retail_screen_lerp_nodiff_f32(a, b, t)
    } else {
        retail_screen_lerp_diff_f32(a, b, t)
    }
}

/// Per-byte colour interpolation of sub_4584F0: `fild` the byte difference,
/// `fmul` by t, then `fistp` (round according to the by-default nearest-even
/// x87 control word), and subtract from the current byte.
fn retail_screen_lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let mut out = 0u32;
    for sh in [0u32, 8, 16, 24] {
        let ca = ((a >> sh) & 0xFF) as i32;
        let cb = ((b >> sh) & 0xFF) as i32;
        let d = (ca - cb) as f32;
        let delta = (d as f64 * t as f64).round_ties_even() as i32;
        out |= (((ca - delta) as u32) & 0xFF) << sh;
    }
    out
}

/// `sub_456C00` colour channels: unpack the packed ARGB word to the four
/// float fields (`+20` alpha, `+24` red, `+28` green, `+32` blue).
#[inline]
fn retail_screen_color_channels(c: u32) -> [f32; 4] {
    [
        ((c >> 24) & 0xFF) as f32,
        ((c >> 16) & 0xFF) as f32,
        ((c >> 8) & 0xFF) as f32,
        (c & 0xFF) as f32,
    ]
}

/// Final `sub_456C00` pack: `fld [rec+0x14..0x20]; fistp` (nearest-even by the
/// default x87 control word), then `& 0xFF` and shift into the Rvx colour.
/// Verified with the double-clipped SHDD corner: the intermediate channels
/// are NOT rounded between the two planes (unlike `sub_4584F0` bytes).
#[inline]
fn retail_screen_color_pack(c: [f32; 4]) -> u32 {
    let mut out = 0u32;
    for (i, &x) in c.iter().enumerate() {
        let b = (x.round_ties_even().clamp(0.0, 255.0)) as u32;
        out |= (b & 0xFF) << (24 - 8 * i as u32);
    }
    out
}

/// One `sub_4584F0` plane block.
///
/// `bit` is the outside flag the block filters on (`0x10` depth, `4` y>max,
/// `8` y<min, `1` x<min, `2` x>max), `limit` the value the clipped coordinate
/// is set to, and `axis` 0=x, 1=y, 2=depth-slot.  Each block walks the
/// current polygon edges from the LAST vertex (`cur=i, next=i+1 cyclically`
/// starting at i=n-1), keeps every inside vertex and creates one intersection
/// per flag change, exactly like the decompiled do/while loops.
fn retail_screen_plane_into(
    poly: &[RetailScreenVertex],
    out: &mut [RetailScreenVertex; 16],
    bit: u8,
    limit: f32,
    axis: u8,
    width: f32,
    height: f32,
) -> usize {
    let n = poly.len();
    let mut m = 0usize;
    for k in 0..n {
        let cur = poly[(k + n - 1) % n];
        let next = poly[k % n];
        let cur_out = cur.flags & bit != 0;
        let next_out = next.flags & bit != 0;
        if !cur_out {
            debug_assert!(m < out.len());
            out[m] = cur;
            m += 1;
        }
        if cur_out != next_out {
            let (a, b) = match axis {
                0 => (cur.x, next.x),
                1 => (cur.y, next.y),
                _ => (cur.z_slot, next.z_slot),
            };
            let t = ((a as f64 - limit as f64) / (a as f64 - b as f64)) as f32;
            // sub_4584F0 computes the geometry/UV words with the t above,
            // *then* checks `if (t > 1 || t < 0)` and recomputes t for the
            // colour channels only (`cur / (cur - next)`, the w=0 crossing).
            // The decompiled assignment to v62 sits between the geometry writes
            // and the colour block, so the two parameters must be kept apart.
            let t_color = if bit == 0x10 && (t > 1.0 || t < 0.0) {
                (a as f64 / (a as f64 - b as f64)) as f32
            } else {
                t
            };
            let color = retail_screen_lerp_color(cur.color, next.color, t_color);
            let color_f = if crate::projection::retail_clip_nodiff_enabled() {
                // sub_456C00: x87 float channels, one f32 store per plane.
                let mut cf = [0.0f32; 4];
                for k in 0..4 {
                    cf[k] = retail_screen_lerp_nodiff_f32(cur.color_f[k], next.color_f[k], t_color);
                }
                cf
            } else {
                retail_screen_color_channels(color)
            };
            let mut nv = RetailScreenVertex {
                x: retail_screen_lerp(cur.x, next.x, t),
                y: retail_screen_lerp(cur.y, next.y, t),
                z_slot: retail_screen_lerp(cur.z_slot, next.z_slot, t),
                rhw: retail_screen_lerp(cur.rhw, next.rhw, t),
                color,
                color_f,
                u: retail_screen_lerp(cur.u, next.u, t),
                v: retail_screen_lerp(cur.v, next.v, t),
                flags: cur.flags,
            };
            match bit {
                0x10 => {
                    nv.z_slot = limit;
                    nv.flags = 0x10 | retail_screen_flags(nv.x, nv.y, width, height);
                }
                4 | 8 => {
                    nv.y = limit;
                    nv.flags = (cur.flags & 0xF0)
                        | bit
                        | (retail_screen_flags(nv.x, nv.y, width, height) & 0x03);
                }
                1 | 2 => {
                    nv.x = limit;
                    nv.flags = (cur.flags & 0xFC) | bit;
                }
                _ => unreachable!(),
            }
            debug_assert!(m < out.len());
            out[m] = nv;
            m += 1;
        }
    }
    m
}

/// Full retail `sub_4584F0` clipper: clip in screen space, order the polygon
/// as the retail depth/y/x plane blocks do, then apply the per-vertex tail
/// (rhw reciprocal UV restore, specular clear, depth law on the depth slot).
///
/// sub_4584F0 is only entered (`sub_455870 -> sub_4584F0`) when at least one
/// of the three flag bytes is non-zero; an all-inside triangle is passed
/// through untouched and is returned bit-identical here.
pub(crate) fn clip_rvx_triangle_retail_screen(
    a: &Rvx,
    b: &Rvx,
    c: &Rvx,
    width: f32,
    height: f32,
) -> Vec<Rvx> {
    let seed = retail_screen_input(a, width, height);
    let mut poly = [seed; 16];
    poly[1] = retail_screen_input(b, width, height);
    poly[2] = retail_screen_input(c, width, height);
    let mut len = 3usize;
    let mut scratch = [seed; 16];
    let mut any = poly[..len].iter().fold(0u8, |acc, v| acc | v.flags);
    if any == 0 {
        return vec![*a, *b, *c];
    }
    let ymin = height / 18.0;
    let ymax = height - ymin;
    if any & 0x10 != 0 {
        len = retail_screen_plane_into(&poly[..len], &mut scratch, 0x10, 1.0, 2, width, height);
        if len < 3 {
            return Vec::new();
        }
        poly[..len].copy_from_slice(&scratch[..len]);
        any = poly[..len].iter().fold(0u8, |acc, v| acc | v.flags);
    }
    if any & 0x0C != 0 {
        // 0x4 (below the bottom limit, flag 4) is handled before 0x8 (top).
        for (bit, limit) in [(4u8, ymax), (8u8, ymin)] {
            if any & bit != 0 {
                len = retail_screen_plane_into(
                    &poly[..len],
                    &mut scratch,
                    bit,
                    limit,
                    1,
                    width,
                    height,
                );
                if len < 3 {
                    return Vec::new();
                }
                poly[..len].copy_from_slice(&scratch[..len]);
            }
        }
        any = poly[..len].iter().fold(0u8, |acc, v| acc | v.flags);
    }
    if any & 0x03 != 0 {
        for (bit, limit) in [(1u8, 0.0f32), (2u8, width)] {
            if any & bit != 0 {
                len = retail_screen_plane_into(
                    &poly[..len],
                    &mut scratch,
                    bit,
                    limit,
                    0,
                    width,
                    height,
                );
                if len < 3 {
                    return Vec::new();
                }
                poly[..len].copy_from_slice(&scratch[..len]);
            }
        }
    }
    let mut out = Vec::with_capacity(len);
    for v in &poly[..len] {
        let inv = 1.0f32 / v.rhw;
        let z = if v.z_slot.to_bits() <= 0x3F80_0000 {
            nfs4_gfx::thrash::retail_depth_from_rhw(v.z_slot)
        } else {
            // sub_4584F0's guard (`sign || bits > 1.0f`) sets the pre-law
            // value to 0, i.e. `0.2f + 0.8f * 0`.
            0.2f32
        };
        let color = if crate::projection::retail_clip_nodiff_enabled() {
            retail_screen_color_pack(v.color_f)
        } else {
            v.color
        };
        out.push(Rvx::new(v.x, v.y, z, v.rhw, color, v.u * inv, v.v * inv));
    }
    out
}

/// Retail `sub_4584F0` clipper used by the default scene path: clip in
/// screen space with the decompiled per-plane order and x87 (53-bit)
/// rounding, exactly as the retail routine does.  With the retail depth law
/// disabled (`NFS4_RETAIL_DEPTH=0`) the old clip-space reconstruction is kept
/// for that diagnostic mode.
pub fn clip_rvx_triangle_retail_order(
    a: &Rvx,
    b: &Rvx,
    c: &Rvx,
    width: f32,
    height: f32,
) -> Vec<Rvx> {
    if nfs4_gfx::thrash::retail_depth_remap_enabled() {
        clip_rvx_triangle_retail_screen(a, b, c, width, height)
    } else {
        clip_rvx_triangle_impl(a, b, c, width, height, true, false)
    }
}

pub fn clip_rvx_triangle(a: &Rvx, b: &Rvx, c: &Rvx, width: f32, height: f32) -> Vec<Rvx> {
    clip_rvx_triangle_impl(a, b, c, width, height, false, false)
}

/// Retail sub_4584F0 fan order for an already ordered convex clip polygon:
/// root stays poly[0] and triangles are emitted from the tail backwards:
/// (0,n-2,n-1), (0,n-3,n-2), ..., (0,1,2).  Returns local index triples.
pub fn retail_fan_triangles(n: usize) -> Vec<[usize; 3]> {
    if n < 3 {
        return Vec::new();
    }
    (1..n - 1).rev().map(|k| [0, k, k + 1]).collect()
}

/// Decision for a FRD global kind-1 horizon polygon from its already projected
/// screen-space Rvx vertices and effective retail-oriented child triangles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HorizonFrontDecision {
    /// At least one child has positive signed screen area; keep the polygon.
    FrontKeep,
    /// All child triangles have signed area <= 0 and all vertices passed the
    /// safety guard; the whole polygon is back-facing.
    BackCull,
    /// A vertex is non-finite, behind/on the camera plane (`rhw <= 0`), or at
    /// or behind the near plane (`z <= 0`).  Do not cull: hand the polygon to
    /// the normal CPU clipper instead of trusting a potentially unstable
    /// projected signed area.
    GuardKeep,
}

/// Pure front/back predicate for global kind-1 horizon polygons.
/// `screen_vertices` is the full projected Rvx array; `vertex_base` points at
/// the four emitted vertex slots of this polygon and `triangles` are absolute
/// indices into that array (retail-oriented child triangles).
pub fn horizon_front_decision(
    screen_vertices: &[Rvx],
    vertex_base: u32,
    triangles: &[[u32; 3]],
) -> HorizonFrontDecision {
    let start = vertex_base as usize;
    let Some(poly) = screen_vertices.get(start..start + 4) else {
        return HorizonFrontDecision::GuardKeep;
    };
    for v in poly {
        if !v.x.is_finite()
            || !v.y.is_finite()
            || !v.z.is_finite()
            || !v.rhw.is_finite()
            || v.rhw <= 0.0
            || v.z <= 0.0
        {
            return HorizonFrontDecision::GuardKeep;
        }
    }
    let mut any_front = false;
    for tri in triangles {
        let (Some(a), Some(b), Some(c)) = (
            screen_vertices.get(tri[0] as usize),
            screen_vertices.get(tri[1] as usize),
            screen_vertices.get(tri[2] as usize),
        ) else {
            return HorizonFrontDecision::GuardKeep;
        };
        let area2 = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if !area2.is_finite() {
            return HorizonFrontDecision::GuardKeep;
        }
        if area2 > 0.0 {
            any_front = true;
        }
    }
    if triangles.is_empty() {
        HorizonFrontDecision::GuardKeep
    } else if any_front {
        HorizonFrontDecision::FrontKeep
    } else {
        HorizonFrontDecision::BackCull
    }
}

/// R553/554 retail static FRD quad selector decision (sub_434690).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrdQuadDecision {
    SkipZ,
    SkipCommon,
    EmitTex8000,
    EmitTwoSided,
    EmitFront,
    SkipBack,
}
impl FrdQuadDecision {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SkipZ => "skip_z",
            Self::SkipCommon => "skip_common",
            Self::EmitTex8000 => "emit_tex8000",
            Self::EmitTwoSided => "emit_or10",
            Self::EmitFront => "emit_front",
            Self::SkipBack => "skip_back",
        }
    }
}
/// Reconstruct the transformed-vertex `byte20` validity flags used by the
/// retail selector for the main 4:3 view (R553 captured vertices).
pub fn frd_quad_byte20_main(p: Rvx, width: f32, height: f32) -> u8 {
    if !p.rhw.is_finite() || p.rhw < 0.0 || p.rhw >= 1.0 {
        return 16;
    }
    let mut f = 0u8;
    let ylo = height / 18.0;
    let yhi = height * 17.0 / 18.0;
    if p.y < 0.0 || p.y < ylo {
        f |= 8;
    } else if p.y > yhi {
        f |= 4;
    }
    if p.x < 0.0 {
        f |= 1;
    } else if p.x > width {
        f |= 2;
    }
    f
}
/// Pure R553 p1-validated sub_434690 predicate. `z_threshold` is 500 main /
/// 150 mirror; `mode` is 0 main / 1 mirror. The byte20 reconstruction is the
/// main-view boundary mapping (the runtime engine path filters main view).
pub fn frd_quad_exact_decision(
    vertices: [Rvx; 4],
    raw_texflags: u16,
    width: f32,
    height: f32,
    z_threshold: f32,
    mode: u8,
) -> FrdQuadDecision {
    let [v0, v1, v2, v3] = vertices;
    let w1 = 1.0 / v1.rhw;
    if !(w1 <= z_threshold) {
        return FrdQuadDecision::SkipZ;
    }
    let flags = [
        frd_quad_byte20_main(v0, width, height),
        frd_quad_byte20_main(v1, width, height),
        frd_quad_byte20_main(v2, width, height),
        frd_quad_byte20_main(v3, width, height),
    ];
    if (flags[0] & flags[1] & flags[2] & flags[3]) != 0 {
        return FrdQuadDecision::SkipCommon;
    }
    if raw_texflags & 0x8000 != 0 {
        return FrdQuadDecision::EmitTex8000;
    }
    if flags.iter().any(|f| f & 0x10 != 0) {
        return FrdQuadDecision::EmitTwoSided;
    }
    let b1 = (v1.y - v0.y) * (v3.x - v0.x) < (v3.y - v0.y) * (v1.x - v0.x);
    let b2 = (v1.y - v3.y) * (v2.x - v3.x) < (v2.y - v3.y) * (v1.x - v3.x);
    let matches = |b: bool| if mode == 0 { !b } else { b };
    if matches(b1) || matches(b2) {
        FrdQuadDecision::EmitFront
    } else {
        FrdQuadDecision::SkipBack
    }
}

/// Fog falloff, mirroring vulkana's fragment fog modes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FogMode {
    /// D3D FOG_LINEAR: (d - start) / (end - start).
    #[default]
    Linear,
    /// D3D FOG_EXP: 1 - exp(-density * d).
    Exp,
    /// D3D FOG_EXP2: 1 - exp(-(density * d)^2).
    Exp2,
}

/// Simple directional + ambient lighting from TrackEnv's sun settings.
#[derive(Debug, Clone, Copy)]
pub struct Lighting {
    /// Unit vector towards the sun.
    pub sun: Vec3,
    /// Linear RGB sun colour.
    pub sun_color: [f32; 3],
    /// Ambient floor in `[0, 1]`.
    pub ambient: f32,
    /// Ambient tint (sky bounce); white = neutral.
    pub ambient_color: [f32; 3],
    /// Ignore baked vertex shading (used inside tunnels so rock faces read
    /// uniformly instead of following the outdoor lightmap).
    pub flat: bool,
    /// Inside a tunnel: brighten walls/road and darken the soffit so the
    /// interior reads like the reference's rock cut-and-cover.
    pub tunnel: bool,
}

impl Lighting {
    /// Blinn-Phong specular for view-dependent highlights. The capture's asphalt
    /// carries a broad blue reflection of the sky which a Lambert term cannot
    /// produce; this is added on top of `shade` for surfaces that face up.
    pub fn specular(&self, normal: Vec3, to_view: Vec3) -> [f32; 3] {
        self.specular_with_env(normal, to_view, &SceneEnv::from_env())
    }

    pub(crate) fn specular_with_env(
        &self,
        normal: Vec3,
        to_view: Vec3,
        env: &SceneEnv,
    ) -> [f32; 3] {
        let strength = env.spec_k;
        if strength <= 0.0 {
            return [0.0; 3];
        }
        let n = normal.normalize_or_zero();
        if n.y < 0.6 {
            return [0.0; 3];
        }
        let v = to_view.normalize_or_zero();
        let h = (self.sun + v).normalize_or_zero();
        let d = n.dot(h).max(0.0);
        let k = d.powf(env.spec_pow) * strength;
        // Sky-tinted, like the reflection the reference shows.
        [k * 0.55, k * 0.60, k * 0.95]
    }

    pub fn shade(&self, normal: Vec3) -> [f32; 3] {
        self.shade_with_env(normal, &SceneEnv::from_env())
    }

    pub(crate) fn shade_with_env(&self, normal: Vec3, env: &SceneEnv) -> [f32; 3] {
        let lambert = normal.normalize_or_zero().dot(self.sun).max(0.0);
        let factor = (self.ambient + (1.0 - self.ambient) * lambert).clamp(0.0, 1.0);
        let mut out = [0.0f32; 3];
        for (i, o) in out.iter_mut().enumerate() {
            let c = self.sun_color[i];
            *o = factor * (1.0 + (c - 1.0) * 0.35) * self.ambient_color[i];
        }
        // Wet-road sheen: retail's asphalt carries a broad blue reflection of the
        // sky that a pure Lambert term cannot produce. Up-facing surfaces get a
        // flat additive lift tinted towards the sky (NFS4_ROAD_SHEEN).
        let sheen = env.road_sheen;
        if sheen > 0.0 {
            let n = normal.normalize_or_zero();
            if n.y > 0.75 {
                let k = sheen * n.y;
                out[0] += k * 0.42;
                out[1] += k * 0.46;
                out[2] += k * 0.72;
            }
        }
        if self.tunnel {
            let n = normal.normalize_or_zero();
            // Measured against uk_tunnel: the reference's roof reads (120,120,122)
            // where ours reached (62,73,85), and its walls (35,36,66) against our
            // (52,60,81), so the soffit needs lifting and the walls lowering.
            let prof = if n.y < -0.3 {
                env.tun_soffit
            } else if n.y.abs() < 0.4 {
                env.tun_wall
            } else {
                env.tun_floor
            };
            for o in out.iter_mut() {
                *o = (*o * prof).min(3.0);
            }
        }
        out
    }
}

/// Multiply an ARGB colour by per-channel lighting factors.
pub fn modulate_shade(color: u32, shade: [f32; 3]) -> u32 {
    let ch = |shift: u32, idx: usize| -> u32 {
        let c = ((color >> shift) & 0xFF) as f32 / 255.0;
        (c * shade[idx]).clamp(0.0, 1.0).mul_add(255.0, 0.5) as u32
    };
    (color & 0xFF00_0000) | (ch(16, 0) << 16) | (ch(8, 1) << 8) | ch(0, 2)
}

#[derive(Debug, Clone, Copy)]
pub struct Fog {
    /// Camera position in world space.
    pub camera: Vec3,
    pub color: [f32; 3],
    pub start: f32,
    pub end: f32,
    pub mode: FogMode,
    /// Exponential fog density (ignored by `Linear`).
    pub density: f32,
}

impl Fog {
    /// Blend factor in `[0, 1]`: 0 = clear, 1 = fully fogged.
    pub fn factor(&self, distance: f32) -> f32 {
        let d = distance.max(0.0);
        match self.mode {
            FogMode::Linear => {
                ((d - self.start) / (self.end - self.start).max(1.0)).clamp(0.0, 1.0)
            }
            FogMode::Exp => (1.0 - (-self.density * d).exp()).clamp(0.0, 1.0),
            FogMode::Exp2 => {
                let x = self.density * d;
                (1.0 - (-x * x).exp()).clamp(0.0, 1.0)
            }
        }
    }
}

fn lerp_color(c: u32, target: [f32; 3], t: f32) -> u32 {
    let ch = |shift: u32| -> u32 {
        let a = ((c >> shift) & 0xFF) as f32 / 255.0;
        let b = target[match shift {
            16 => 0,
            8 => 1,
            _ => 2,
        }];
        (((a + (b - a) * t).clamp(0.0, 1.0)) * 255.0) as u32
    };
    (c & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

pub fn modulate(a: u32, b: u32) -> u32 {
    let f =
        |shift: u32| -> u32 { ((((a >> shift) & 0xFF) * ((b >> shift) & 0xFF)) / 255) << shift };
    f(24) | f(16) | f(8) | f(0)
}

/// A debug scene: checkerboard ground and coloured pillars. It validates the
/// THRASH/Vulkan path before real track data is loaded.
pub fn demo_scene() -> Mesh {
    let mut mesh = Mesh::default();
    let size = 200.0f32;
    let quads = 40u32;
    let step = size / quads as f32;
    let ground_base = mesh.vertices.len() as u32;

    for z in 0..quads {
        for x in 0..quads {
            let x0 = -size * 0.5 + x as f32 * step;
            let z0 = -size * 0.5 + z as f32 * step;
            let shade = if (x + z) % 2 == 0 {
                0xFFC0_C0C0
            } else {
                0xFF60_6060
            };
            for (dx, dz) in [(0.0, 0.0), (step, 0.0), (step, step), (0.0, step)] {
                mesh.vertices.push(SceneVertex {
                    position: Vec3::new(x0 + dx, 0.0, z0 + dz),
                    normal: Vec3::Y,
                    uv: [(x0 + dx) / 8.0, (z0 + dz) / 8.0],
                    color: shade,
                    billboard: None,
                    unlit: false,
                    retail_object_local: None,
                    retail_object_origin: None,
                    retail_shadow_view: false,
                });
            }
        }
    }

    // Build a single ground batch.
    let mut ground_indices = Vec::with_capacity(quads as usize * quads as usize * 6);
    for q in 0..(quads * quads) {
        let base = ground_base + q * 4;
        ground_indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh.batches.push(Batch {
        texture: "checker".into(),
        indices: ground_indices,
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: false,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });

    // Pillars to make depth and perspective visible.
    let mut pillar_indices = Vec::new();
    for (i, (px, pz)) in [
        (-20.0f32, -10.0f32),
        (15.0, 8.0),
        (0.0, -30.0),
        (30.0, -25.0),
    ]
    .iter()
    .enumerate()
    {
        let h = 6.0 + i as f32 * 2.0;
        let w = 2.0;
        let base = mesh.vertices.len() as u32;
        let colour = 0xFF80_4020u32.wrapping_add(i as u32 * 0x0030_1000);
        let corners = [
            Vec3::new(px - w, 0.0, pz - w),
            Vec3::new(px + w, 0.0, pz - w),
            Vec3::new(px + w, 0.0, pz + w),
            Vec3::new(px - w, 0.0, pz + w),
        ];
        for c in corners {
            mesh.vertices.push(SceneVertex {
                position: c,
                normal: Vec3::Y,
                uv: [0.0, 1.0],
                color: colour,
                billboard: None,
                unlit: false,
                retail_object_local: None,
                retail_object_origin: None,
                retail_shadow_view: false,
            });
        }
        for c in corners {
            mesh.vertices.push(SceneVertex {
                position: c + Vec3::Y * h,
                normal: Vec3::Y,
                uv: [0.0, 0.0],
                color: colour,
                billboard: None,
                unlit: false,
                retail_object_local: None,
                retail_object_origin: None,
                retail_shadow_view: false,
            });
        }
        for i in 0..4u32 {
            let j = (i + 1) % 4;
            let (b, t) = (base + i, base + j);
            let (bt, tt) = (base + 4 + i, base + 4 + j);
            pillar_indices.extend_from_slice(&[b, bt, tt, b, tt, t]);
        }
    }
    mesh.batches.push(Batch {
        texture: "checker".into(),
        indices: pillar_indices,
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: false,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fog(mode: FogMode) -> Fog {
        Fog {
            camera: Vec3::ZERO,
            color: [0.0; 3],
            start: 100.0,
            end: 300.0,
            mode,
            density: 0.01,
        }
    }

    #[test]
    fn linear_fog_clamps() {
        let f = fog(FogMode::Linear);
        assert_eq!(f.factor(0.0), 0.0);
        assert!((f.factor(200.0) - 0.5).abs() < 1e-6);
        assert_eq!(f.factor(1000.0), 1.0);
    }

    #[test]
    fn exp_fog_is_monotonic() {
        let f = fog(FogMode::Exp);
        let a = f.factor(50.0);
        let b = f.factor(150.0);
        assert!(a > 0.0 && b > a && b < 1.0);
    }

    #[test]
    fn exp2_starts_slower_than_exp() {
        let e = fog(FogMode::Exp).factor(50.0);
        let e2 = fog(FogMode::Exp2).factor(50.0);
        assert!(e2 < e, "exp2={e2} exp={e}");
    }
}

#[cfg(test)]
mod modulate_tests {
    use super::*;

    #[test]
    fn modulate_scales_rgb_and_keeps_alpha() {
        let c = modulate_shade(0xFFFF_FFFF, [0.5, 0.25, 0.0]);
        assert_eq!(c >> 24, 0xFF);
        assert_eq!((c >> 16) & 0xFF, 128);
        assert_eq!((c >> 8) & 0xFF, 64);
        assert_eq!(c & 0xFF, 0);
    }
}

#[cfg(test)]
mod billboard_tests {
    use super::*;

    #[test]
    fn corners_form_a_camera_facing_quad() {
        let b = Billboard {
            center: Vec3::new(0.0, 1.0, 0.0),
            half_w: 1.0,
            half_h: 1.0,
            corner: 1,
            yaw: 0.0,
            retail_local: None,
            retail_origin: None,
        };
        let br = b.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((br.x - 1.0).abs() < 1e-5, "br {br:?}");
        assert!((br.y - 0.0).abs() < 1e-5);
        let mut tl = b;
        tl.corner = 3;
        let p = tl.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((p.x + 1.0).abs() < 1e-5);
        assert!((p.y - 2.0).abs() < 1e-5);
    }

    #[test]
    fn yaw_rotates_about_camera_axis_and_zero_is_unchanged() {
        // Camera on -Z looking toward +Z: camera-facing right is +X, dir is +Z.
        let b = Billboard {
            center: Vec3::new(0.0, 1.0, 0.0),
            half_w: 1.0,
            half_h: 1.0,
            corner: 2,
            yaw: 0.0,
            retail_local: None,
            retail_origin: None,
        };
        let p0 = b.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((p0.x - 1.0).abs() < 1e-5);
        assert!((p0.z - 0.0).abs() < 1e-5);
        // Retail TRF card yaw: axis = right*cos + dir*sin, corner 2 = +axis +Y.
        let yaw = 10.66f32.to_radians();
        let by = Billboard { yaw, ..b };
        let p1 = by.position(Vec3::new(0.0, 1.0, -10.0));
        assert!((p1.x - yaw.cos()).abs() < 1e-5);
        assert!((p1.z - yaw.sin()).abs() < 1e-5);
        assert!(((p1 - b.center).length() - (2.0f32).sqrt()).abs() < 1e-5);
    }
}

#[cfg(test)]
mod lighting_tests {
    use super::*;

    #[test]
    fn facing_the_sun_is_brighter_than_away() {
        let l = Lighting {
            sun: Vec3::Y,
            sun_color: [1.0; 3],
            ambient: 0.3,
            ambient_color: [1.0; 3],
            flat: false,
            tunnel: false,
        };
        let up = l.shade(Vec3::Y)[0];
        let down = l.shade(Vec3::NEG_Y)[0];
        assert!(up > down, "up {up} down {down}");
        assert!((down - 0.3).abs() < 1e-6);
        assert!((up - 1.0).abs() < 1e-6);
    }
}

/// Retail `sub_432230`: per-vertex-colour ARGB ambient scaling.
/// `r/g/b` are percentages (100 = identity); below 100 multiplies the channel,
/// above 100 lerps it toward 255: `c += (255-c)*(pct-100)/100` (integer math).
/// The pairfinal dump's `ambient.r/g/b` are all 100 -> identity.
pub fn ambient_scale_argb(color: u32, r: i32, g: i32, b: i32) -> u32 {
    let scale = |c: i32, pct: i32| -> i32 {
        if pct == 100 {
            c
        } else if pct <= 100 {
            pct * c / 100
        } else {
            c + (255 - c) * (pct - 100) / 100
        }
    };
    let a = color & 0xFF00_0000;
    let rr = (color >> 16) & 0xFF;
    let gg = (color >> 8) & 0xFF;
    let bb = color & 0xFF;
    (scale(rr as i32, r) as u32) << 16
        | (scale(gg as i32, g) as u32) << 8
        | (scale(bb as i32, b) as u32)
        | a
}

#[cfg(test)]
mod ambient_scale_dump_tests {
    use super::*;

    #[test]
    fn dump_ambient_100_is_identity() {
        // docs/data/pairfinal_state.json: ambient.r/g/b = 100,100,100
        for c in [0xFF00_0000u32, 0xFFFF_FFFF, 0xFF12_3456, 0x80102030] {
            assert_eq!(ambient_scale_argb(c, 100, 100, 100), c);
        }
    }

    #[test]
    fn sub_432230_lerp_rules() {
        assert_eq!(ambient_scale_argb(0xFF80_4020, 50, 50, 50), 0xFF40_2010);
        // pct > 100: c + (255-c)*extra/100
        assert_eq!(ambient_scale_argb(0xFF80_4020, 200, 200, 200), 0xFFFF_FFFF);
        assert_eq!(ambient_scale_argb(0x0010_2030, 100, 100, 100), 0x0010_2030);
    }
}

/// `sub_4C70A0` fog-field clamps: density 0..100 (`dword_7C85F0`), number of
/// regions 0..31 (`dword_7C85F4`). pairfinal dump: density=30, regions=4
/// (both in range -> identity).
pub fn retail_clamp_fog_fields(density: i32, regions: i32) -> (i32, i32) {
    (density.clamp(0, 100), regions.clamp(0, 31))
}

/// `sub_4C70A0` light.rho clamp: x87 min/max between 0 and flt_5994C3, which
/// the pairfinal dump holds as 0.5. Dump light.rho=0.15 -> identity.
pub fn retail_clamp_light_rho(v: f32) -> f32 {
    v.clamp(0.0, 0.5)
}

/// `sub_4C70A0` ambient channel clamp: each of `[light] AmbientRed/Green/Blue`
/// is clamped to 0..200 (`dword_5BA2F0/F4/F8`). pairfinal dump: 100,100,100.
pub fn retail_clamp_ambient(v: i32) -> i32 {
    v.clamp(0, 200)
}

/// `sub_4C70A0` fog.horizon clamp (x87 min/max between 0 and 1).
pub fn retail_clamp_fog_horizon(h: f32) -> f32 {
    h.clamp(0.0, 1.0)
}

/// `sub_4C70A0`: `FogColor=[r,g,b]` -> 0x00RRGGBB (the dump's fog.color).
pub fn retail_fog_color(r: u8, g: u8, b: u8) -> u32 {
    ((r as u32) << 16) | ((g as u32) << 8) | b as u32
}

/// `sub_4C9C30`: rebuild the 17-entry sky palette (`dword_7C84C8`) at runtime.
///
/// Inputs are the TR.INI colours held in `byte_7C84C0..C6` after `sub_4C70A0`:
/// `hrzSunColor` (dumped 0x00DCDC64), `hrzOppositeSunColor` (0x006464B4) and
/// `hrzSkyTopColor` (0x00A0A0C8). For i in 0..8 the retail loop computes
/// `dword_7C84CC[i] = dword_7C84C8[16-i] = lerp_floor(sun, opposite, i/8)`
/// per byte with signed arithmetic shift (so negative deltas floor); index 0
/// is the sky-top colour. The returned table matches the pairfinal dump
/// element for element (see `sky_palette_dump_tests`).
pub fn retail_sky_palette(sky_top: u32, sun: u32, opposite_sun: u32) -> [u32; 17] {
    let channel = |c: u32, shift: u32| ((c >> shift) & 0xFF) as i32;
    let step = |shift: u32, i: i32| -> u32 {
        let base = channel(sun, shift);
        let delta = channel(opposite_sun, shift) - base;
        (base + ((i * delta) >> 3)) as u32
    };
    let mut out = [sky_top; 17];
    for i in 0..8i32 {
        let c = (step(16, i) << 16) | (step(8, i) << 8) | step(0, i);
        out[1 + i as usize] = c;
        out[16 - i as usize] = c;
    }
    out
}

#[cfg(test)]
mod sky_palette_dump_tests {
    use super::*;

    #[test]
    fn retail_sky_palette_matches_pairfinal_dump() {
        // docs/data/pairfinal_state.json arrays["sky.palette"] (hex32 -> u32).
        let dump: [u32; 17] = [
            0x00A0_A0C8,
            0x00DC_DC64,
            0x00CD_CD6E,
            0x00BE_BE78,
            0x00AF_AF82,
            0x00A0_A08C,
            0x0091_9196,
            0x0082_82A0,
            0x0073_73AA,
            0x0073_73AA,
            0x0082_82A0,
            0x0091_9196,
            0x00A0_A08C,
            0x00AF_AF82,
            0x00BE_BE78,
            0x00CD_CD6E,
            0x00DC_DC64,
        ];
        assert_eq!(
            retail_sky_palette(0x00A0_A0C8, 0x00DC_DC64, 0x0064_64B4),
            dump
        );
        // The draw-side ring table (0x7C84D0, 16 entries) equals palette[2..]
        // followed by one extra copy of the sun colour; see sky.ring in YAML.
        let mut ring = [0u32; 16];
        ring[..15].copy_from_slice(&dump[2..]);
        ring[15] = dump[16];
        assert_eq!(ring[0], 0x00CD_CD6E);
        assert_eq!(ring[15], 0x00DC_DC64);
    }
}

#[cfg(test)]
mod fog_clamp_dump_tests {
    use super::*;

    #[test]
    fn pairfinal_fog_fields_survive_clamp() {
        assert_eq!(retail_clamp_fog_fields(30, 4), (30, 4));
        assert_eq!(retail_clamp_fog_fields(-1, -1), (0, 0));
        assert_eq!(retail_clamp_fog_fields(100, 31), (100, 31));
        assert_eq!(retail_clamp_fog_fields(101, 32), (100, 31));
        // pairfinal fog.horizon=0.75 (in 0..1), fog.color=0x009696C8 = (150,150,200)
        assert_eq!(retail_clamp_fog_horizon(0.75), 0.75);
        assert_eq!(retail_clamp_fog_horizon(-0.2), 0.0);
        assert_eq!(retail_clamp_fog_horizon(1.5), 1.0);
        assert_eq!(retail_fog_color(150, 150, 200), 0x0096_96C8);
        // pairfinal ambient.r/g/b = 100 (in 0..200)
        assert_eq!(retail_clamp_ambient(100), 100);
        assert_eq!(retail_clamp_ambient(-1), 0);
        assert_eq!(retail_clamp_ambient(201), 200);
        // flt_5994C3 read from the dump = 0.5; pairfinal light.rho = 0.15
        assert_eq!(retail_clamp_light_rho(0.15), 0.15);
        assert_eq!(retail_clamp_light_rho(-0.1), 0.0);
        assert_eq!(retail_clamp_light_rho(0.9), 0.5);
    }
}

#[cfg(test)]
mod cpu_clip_tests {
    use super::*;
    use glam::Vec4;

    fn rvx(clip: Vec4, w: f32, h: f32) -> Rvx {
        Rvx::from_clip(clip, w, h, 0xFF80_4020, 0.25, 0.75)
    }

    /// Rvx carrying the raw clip z/w (the pre-Round653 mapping). The default
    /// retail depth law has near w=0.8 and an infinite far plane, so far-plane
    /// coverage of the generic clipper (still used with NFS4_RETAIL_DEPTH=0)
    /// builds these inputs directly instead of going through from_clip.
    fn rvx_raw(clip: Vec4, w: f32, h: f32) -> Rvx {
        let ndc = clip.truncate() / clip.w;
        Rvx::new(
            (ndc.x * 0.5 + 0.5) * w,
            (0.5 + ndc.y * 0.5) * h,
            ndc.z,
            1.0 / clip.w,
            0xFF80_4020,
            0.25,
            0.75,
        )
    }

    #[test]
    fn inside_triangle_is_unchanged() {
        let (w, h) = (100.0, 100.0);
        let a = rvx(Vec4::new(-0.5, -0.25, 0.5, 1.0), w, h);
        let b = rvx(Vec4::new(0.5, -0.25, 0.5, 1.0), w, h);
        let c = rvx(Vec4::new(0.0, 0.5, 0.5, 1.0), w, h);
        let out = clip_rvx_triangle(&a, &b, &c, w, h);
        assert_eq!(out.len(), 3);
        for (got, want) in out.iter().zip([a, b, c]) {
            assert!((got.x - want.x).abs() < 1e-4);
            assert!((got.y - want.y).abs() < 1e-4);
            assert!((got.z - want.z).abs() < 1e-6);
            assert_eq!(got.color, want.color);
            assert!((got.u - want.u).abs() < 1e-6);
        }
    }

    #[test]
    fn a_triangle_crossing_the_far_plane_is_clipped_to_four_vertices() {
        let (w, h) = (100.0, 100.0);
        let a = rvx_raw(Vec4::new(-0.5, 0.0, 1.5, 1.0), w, h); // beyond far (z>w)
        let b = rvx(Vec4::new(0.0, 0.5, 0.5, 1.0), w, h);
        let c = rvx(Vec4::new(0.5, 0.0, 0.5, 1.0), w, h);
        let out = clip_rvx_triangle(&a, &b, &c, w, h);
        assert_eq!(out.len(), 4, "far-plane clip must add two vertices");
        for v in &out {
            assert!((0.0..=w).contains(&v.x), "x {}", v.x);
            assert!((0.0..=h).contains(&v.y), "y {}", v.y);
            assert!((0.0..=1.0 + 1e-6).contains(&v.z), "z {}", v.z);
            assert!(v.rhw > 0.0);
        }
        // The clipped boundary vertices lie exactly on the far plane.
        let on_far = out.iter().filter(|v| (v.z - 1.0).abs() < 1e-5).count();
        assert!(on_far >= 2, "expected a clipped far edge, got {out:?}");
    }

    #[test]
    fn triangles_completely_outside_are_rejected() {
        let (w, h) = (100.0, 100.0);
        // Entirely past the far plane.
        let a = rvx_raw(Vec4::new(0.0, 0.0, 2.0, 1.0), w, h);
        let b = rvx_raw(Vec4::new(0.2, 0.0, 2.0, 1.0), w, h);
        let c = rvx_raw(Vec4::new(0.0, 0.2, 2.0, 1.0), w, h);
        assert!(clip_rvx_triangle(&a, &b, &c, w, h).is_empty());
        // Entirely left of the frustum (x < -w).
        let a = rvx(Vec4::new(-2.0, 0.0, 0.5, 1.0), w, h);
        let b = rvx(Vec4::new(-1.5, 0.0, 0.5, 1.0), w, h);
        let c = rvx(Vec4::new(-1.5, 0.2, 0.5, 1.0), w, h);
        assert!(clip_rvx_triangle(&a, &b, &c, w, h).is_empty());
    }

    #[test]
    fn clipping_a_screen_edge_keeps_vertices_in_bounds_with_nonunit_w() {
        let (w, h) = (3840.0, 2160.0);
        // Vertices with w != 1: the inverse rvx->clip reconstruction is exercised.
        let a = rvx(Vec4::new(-3.0, 0.0, 0.8, 2.0), w, h); // x=-1.5 ndc < -1
        let b = rvx(Vec4::new(0.5, 1.0, 1.0, 2.0), w, h);
        let c = rvx(Vec4::new(1.0, 0.2, 0.5, 2.0), w, h);
        let out = clip_rvx_triangle(&a, &b, &c, w, h);
        assert!(out.len() >= 3);
        for v in &out {
            assert!(v.x >= -1e-3 && v.x <= w + 1e-3, "x {}", v.x);
            assert!(v.y >= 119.999 && v.y <= 2040.001, "y {}", v.y);
            assert!(v.z >= -1e-6 && v.z <= 1.0 + 1e-6, "z {}", v.z);
            assert!(v.rhw > 0.0);
        }
    }

    #[test]
    fn vertical_clip_window_matches_pairfinal_120_to_2040() {
        let (w, h) = (3840.0, 2160.0);
        // These inputs already carry the retail principal-point shift (the
        // render path applies it in `with_retail_principal_point`), so a large
        // triangle crossing both vertical limits must be clipped to 120/2040.
        let a = rvx(Vec4::new(-0.5, -1.5, 0.5, 1.0), w, h);
        let b = rvx(Vec4::new(0.5, -1.5, 0.5, 1.0), w, h);
        let c = rvx(Vec4::new(0.0, 1.5, 0.5, 1.0), w, h);
        let out = clip_rvx_triangle(&a, &b, &c, w, h);
        assert!(out.len() >= 3);
        let min_y = out.iter().map(|v| v.y).fold(f32::INFINITY, f32::min);
        let max_y = out.iter().map(|v| v.y).fold(f32::NEG_INFINITY, f32::max);
        assert!((min_y - 120.0).abs() < 1e-3, "min_y {min_y}");
        assert!((max_y - 2040.0).abs() < 1e-3, "max_y {max_y}");
    }

    #[test]
    fn retail_fan_is_descending_and_matches_q1066_expected_orders() {
        // Retail fan root is poly[0], emitted from the tail backwards.
        assert_eq!(retail_fan_triangles(3), vec![[0, 1, 2]]);
        assert_eq!(retail_fan_triangles(4), vec![[0, 2, 3], [0, 1, 2]]);
        assert_eq!(
            retail_fan_triangles(5),
            vec![[0, 3, 4], [0, 2, 3], [0, 1, 2]]
        );
        // R540 q1066: retail rotated pentagon order [P3,P4,P0,P1,P2]
        // (root P3) gives O2=(P3,P1,P2), O1=(P3,P0,P1), oldM=(P3,P4,P0).
        let pent = ["P3", "P4", "P0", "P1", "P2"];
        let got_pent: Vec<[&str; 3]> = retail_fan_triangles(pent.len())
            .into_iter()
            .map(|t| [pent[t[0]], pent[t[1]], pent[t[2]]])
            .collect();
        assert_eq!(
            got_pent,
            vec![["P3", "P1", "P2"], ["P3", "P0", "P1"], ["P3", "P4", "P0"]]
        );
        // R540 q1066 rotated quad [S,P1,Q,R] gives (S,Q,R),(S,P1,Q).
        let quad = ["S", "P1", "Q", "R"];
        let got_quad: Vec<[&str; 3]> = retail_fan_triangles(quad.len())
            .into_iter()
            .map(|t| [quad[t[0]], quad[t[1]], quad[t[2]]])
            .collect();
        assert_eq!(got_quad, vec![["S", "Q", "R"], ["S", "P1", "Q"]]);
    }

    #[test]
    fn retail_order_clip_reapplies_depth_law_after_clipping() {
        // sub_4584F0 ends every clipped vertex with z = 0.2f + 0.8f*(1 - rhw)
        // on the final rhw; it does not interpolate the pre-remap z through
        // the clip round-trip (that loses the last ULP).
        let (w, h) = (3840.0, 2160.0);
        let a = rvx(Vec4::new(-3.0, 0.0, 0.8, 2.0), w, h);
        let b = rvx(Vec4::new(0.5, 1.0, 1.0, 2.0), w, h);
        let c = rvx(Vec4::new(1.0, 0.2, 0.5, 2.0), w, h);
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert!(out.len() >= 3);
        for v in &out {
            assert_eq!(
                v.z.to_bits(),
                crate::projection::retail_depth_from_rhw(v.rhw).to_bits(),
                "z must follow the post-clip retail law for rhw {}",
                v.rhw
            );
        }
    }

    #[test]
    fn retail_order_all_inside_triangle_does_not_rotate() {
        let (w, h) = (100.0, 100.0);
        // w=2 (rhw=0.5): sub_453FB0 flags `rhw >= 1.0` as the near plane, so
        // a w=1 vertex is outside retail's window and must not be used here.
        let a = rvx(Vec4::new(-1.0, -0.5, 1.0, 2.0), w, h);
        let b = rvx(Vec4::new(1.0, -0.5, 1.0, 2.0), w, h);
        let c = rvx(Vec4::new(0.0, 1.0, 1.0, 2.0), w, h);
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 3);
        for (got, want) in out.iter().zip([a, b, c]) {
            assert!((got.x - want.x).abs() < 1e-4);
            assert!((got.y - want.y).abs() < 1e-4);
        }
    }

    #[test]
    fn retail_order_reverse_start_rotates_upper_x_clipped_triangle() {
        let (w, h) = (100.0, 100.0);
        let a = rvx(Vec4::new(-1.0, -1.0, 1.0, 2.0), w, h);
        let b = rvx(Vec4::new(1.0, -1.0, 1.0, 2.0), w, h);
        let c = rvx(Vec4::new(3.0, 0.0, 1.0, 2.0), w, h);
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 4);
        // Forward order would be [a,b,crossing_bc,crossing_ca].  Retail
        // reverse-start begins at the c->a crossing, then original a,b, and
        // finally the b->c crossing.
        assert!((out[0].x - w).abs() < 1e-3);
        assert!((out[1].x - a.x).abs() < 1e-3 && (out[1].y - a.y).abs() < 1e-3);
        assert!((out[2].x - b.x).abs() < 1e-3 && (out[2].y - b.y).abs() < 1e-3);
        assert!((out[3].x - w).abs() < 1e-3);
        assert!(out[0].y > out[3].y, "reverse-start order, got {out:?}");
    }

    #[test]
    fn retail_branch_order_clips_upper_y_before_upper_x() {
        let (w, h) = (100.0, 100.0);
        let a = rvx(Vec4::new(-1.0, -1.0, 1.0, 2.0), w, h);
        let b = rvx(Vec4::new(1.0, -1.0, 1.0, 2.0), w, h);
        let c = rvx(Vec4::new(3.0, 3.0, 1.0, 2.0), w, h);
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 5);
        let y_upper = h * (0.5 + 0.5 * (8.0 / 9.0));
        let x_upper = w;
        let x_at_y_upper = w * (0.5 + 0.5 * (8.0 / 9.0));
        // Retail branch order 0x4 upper-y before 0x2 upper-x produces two
        // consecutive y=upper edge vertices first (x=w then x=8/9*w).
        assert!((out[0].y - y_upper).abs() < 0.05 && (out[0].x - x_upper).abs() < 0.05);
        assert!(
            (out[1].y - y_upper).abs() < 0.05 && (out[1].x - x_at_y_upper).abs() < 0.05,
            "upper-y must be clipped before upper-x, got {out:?}"
        );
        assert!((out[2].x - a.x).abs() < 1e-3 && (out[2].y - a.y).abs() < 1e-3);
        assert!((out[3].x - b.x).abs() < 1e-3 && (out[3].y - b.y).abs() < 1e-3);
        assert!((out[4].x - x_upper).abs() < 0.05 && (out[4].y - h * 0.75).abs() < 0.05);
    }

    /// Round 661: the leftover SHDD batch 491 tri 4 / ZR01 batch 836 edge
    /// (B and C rhw, t from y) only matches the v4 clipped rhw 0x3f200282
    /// with the inline `sub_456C00` diff; the `sub_4584F0` f32-diff store
    /// form is one ULP higher (0x3f200283).
    #[test]
    fn retail_screen_lerp_456c00_inline_diff_matches_clipped_rhw_bits() {
        let a = f32::from_bits(0x3e33_49fe);
        let b = f32::from_bits(0x3f6a_f695);
        let t = f32::from_bits(0x3f1b_15c3);
        assert_eq!(
            retail_screen_lerp_nodiff_f32(a, b, t).to_bits(),
            0x3f20_0282
        );
        assert_eq!(retail_screen_lerp_diff_f32(a, b, t).to_bits(), 0x3f20_0283);
    }

    /// Round 662: the SHDD batch 491 tri 4 corner is clipped by y>510 and then
    /// by x<0.  sub_456C00 keeps the four colour channels as floats across
    /// both planes and calls `fistp` only when packing the Rvx colour
    /// (0x457dd2..0x457e1a); its corner is 0xFF6F76B8.  Rounding the bytes
    /// after the first plane (sub_4584F0 style) gives 0xFF6F76B7, which was
    /// the last P327 colour miss before this change.
    #[test]
    fn retail_screen_clip_456c00_keeps_float_colour_channels_across_planes() {
        let (w, h) = (960.0, 540.0);
        let a = Rvx::new(
            54.23089599609375,
            326.4642028808594,
            crate::projection::retail_depth_from_rhw(0.17486780881881714),
            0.17486780881881714,
            0xFF8E_97DA,
            1.0,
            0.0,
        );
        let b = Rvx::new(
            345.99822998046875,
            326.39044189453125,
            crate::projection::retail_depth_from_rhw(0.17508694529533386),
            0.17508694529533386,
            0xFF41_4683,
            0.0,
            0.0,
        );
        let c = Rvx::new(
            -222.4794158935547,
            629.4761352539062,
            crate::projection::retail_depth_from_rhw(0.9178250432014465),
            0.9178250432014465,
            0xFF8D_95D9,
            0.0,
            1.0,
        );
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        let corner = out
            .iter()
            .find(|v| v.x == 0.0 && v.y == 510.0)
            .expect("the y=510 then x=0 corner vertex");
        assert_eq!(corner.rhw.to_bits(), 0x3F20_025D);
        assert_eq!(corner.color, 0xFF6F_76B8);
    }

    /// sub_4584F0 works directly on the screen-space vertex words: the clip
    /// parameter is `(cur.axis - limit) / (cur.axis - next.axis)`, the new
    /// word is `cur - (cur - next) * t` (53-bit x87 arithmetic rounded to f32
    /// on every store), UV is premultiplied by rhw at entry and divided by the
    /// final rhw at the tail, the colour byte uses the same t with the x87
    /// `fistp` round-to-nearest-even, and every vertex that goes through the
    /// routine has specular cleared (`v36[i][5] = 0`).  The literal bit
    /// patterns below were computed from that decompiled sequence.
    #[test]
    fn retail_screen_clip_matches_sub_4584f0_interpolation_bits() {
        let (w, h) = (960.0, 540.0);
        let mut a = Rvx::new(
            -100.0,
            200.0,
            crate::projection::retail_depth_from_rhw(0.8),
            0.8,
            0xFF11_2233,
            0.5,
            0.25,
        );
        let mut b = Rvx::new(
            100.0,
            200.0,
            crate::projection::retail_depth_from_rhw(0.4),
            0.4,
            0xFF44_5566,
            0.75,
            0.5,
        );
        let mut c = Rvx::new(
            100.0,
            300.0,
            crate::projection::retail_depth_from_rhw(0.2),
            0.2,
            0xFF77_8899,
            1.0,
            0.75,
        );
        for v in [&mut a, &mut b, &mut c] {
            v.specular = 0x1234_5678;
        }
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 4);
        assert!(out.iter().all(|v| v.specular == 0), "tail clears specular");
        // Reverse-start order: c, cross(c->a), cross(a->b), b.
        assert_eq!(out[0].x.to_bits(), c.x.to_bits());
        assert_eq!(out[3].x.to_bits(), b.x.to_bits());
        // cross(c->a), t = 0.5, clipped exactly to x = 0.
        assert_eq!(out[1].x.to_bits(), 0.0f32.to_bits());
        assert_eq!(out[1].y.to_bits(), 0x437A_0000); // 250.0
        assert_eq!(out[1].rhw.to_bits(), 0x3F00_0000); // 0.5
        assert_eq!(out[1].color, 0xFF44_5566);
        assert_eq!(out[1].u.to_bits(), 0x3F19_999A);
        assert_eq!(out[1].v.to_bits(), 0x3EB3_3334);
        assert_eq!(
            out[1].z.to_bits(),
            crate::projection::retail_depth_from_rhw(0.5).to_bits()
        );
        // cross(a->b), t = 0.5, clipped exactly to x = 0.
        assert_eq!(out[2].x.to_bits(), 0.0f32.to_bits());
        assert_eq!(out[2].y.to_bits(), 0x4348_0000); // 200.0
        assert_eq!(out[2].rhw.to_bits(), 0x3F19_999A);
        // Round 662: the default clipper is the sub_456C00 form, whose colour
        // channels are floats across planes and packed with one `fistp`
        // (0x457dd2..0x457e1a).  At t=0.5 the red/blue channels are exact
        // .5 ties (42.5 -> 42, 76.5 -> 76), so round-to-even gives 0x2A/0x4C.
        // sub_4584F0's per-byte `a - round((a-b)*t)` gives 0x2B/0x4D; that
        // form is still asserted directly below and is selected by
        // NFS4_RETAIL_CLIP_DIFF_F32=1.
        assert_eq!(out[2].color, 0xFF2A_3C4C);
        assert_eq!(
            retail_screen_lerp_color(0xFF11_2233, 0xFF44_5566, 0.5),
            0xFF2B_3C4D
        );
        assert_eq!(out[2].u.to_bits(), 0x3F15_5556);
        assert_eq!(out[2].v.to_bits(), 0x3EAA_AAAB);
        // Surviving originals still go through the tail: u=u_h/rhw in f32.
        assert_eq!(out[0].u.to_bits(), 1.0f32.to_bits());
        assert_eq!(out[0].v.to_bits(), 0.75f32.to_bits());
        assert_eq!(out[3].u.to_bits(), 0.75f32.to_bits());
        assert_eq!(out[3].v.to_bits(), 0.5f32.to_bits());
    }

    /// The `if (t > 1 || t < 0) t = cur / (cur - next)` reassignment in
    /// sub_4584F0 sits after the geometry/UV stores and before the colour
    /// block: geometry keeps the out-of-range t (extrapolation), only the
    /// colour bytes use the w=0 crossing t.
    #[test]
    fn retail_screen_clip_near_plane_keeps_geometry_t_for_colour_t() {
        let (w, h) = (960.0, 540.0);
        let a = Rvx::new(
            100.0,
            100.0,
            crate::projection::retail_depth_from_rhw(-1.0),
            -1.0, // behind the camera -> sub_453FB0 sets flag 0x10
            0xFF00_0000,
            0.0,
            0.0,
        );
        let b = Rvx::new(
            200.0,
            100.0,
            crate::projection::retail_depth_from_rhw(0.5),
            0.5,
            0xFF80_8080,
            0.5,
            0.5,
        );
        let c = Rvx::new(
            200.0,
            200.0,
            crate::projection::retail_depth_from_rhw(0.5),
            0.5,
            0xFFFF_FFFF,
            1.0,
            1.0,
        );
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 4);
        // cross(c->a): geometry t = -1/3 gives x=y=200+(100/3), rhw=1.0;
        // colour uses t=+1/3.
        assert_eq!(out[1].x.to_bits(), 0x4369_5555);
        assert_eq!(out[1].y.to_bits(), 0x4369_5555);
        assert_eq!(out[1].rhw.to_bits(), 0x3F80_0000);
        assert_eq!(out[1].color, 0xFFAA_AAAA);
        assert_eq!(out[1].z.to_bits(), 0.2f32.to_bits());
        assert_eq!(out[1].u.to_bits(), 0x3F2A_AAAB);
        // cross(a->b): geometry t = 4/3 extrapolates, colour t = 2/3.
        assert_eq!(out[2].x.to_bits(), 0x4369_5556);
        assert_eq!(out[2].y.to_bits(), 100.0f32.to_bits());
        assert_eq!(out[2].rhw.to_bits(), 0x3F80_0000);
        assert_eq!(out[2].color, 0xFF55_5555);
        assert_eq!(out[2].u.to_bits(), 0x3EAA_AAAB);
    }

    /// An all-inside triangle never enters sub_455870's clip call (the flag
    /// union is zero); sub_4584F0 is only reached when a flag byte is set.
    /// The default path must hand the three Rvx through bit-identically
    /// rather than clip-space round-tripping them.
    #[test]
    fn retail_screen_clip_all_inside_is_bit_identical() {
        let (w, h) = (960.0, 540.0);
        let a = Rvx::new(
            200.0,
            150.0,
            crate::projection::retail_depth_from_rhw(0.8),
            0.8,
            0xFF11_2233,
            0.5,
            0.25,
        );
        let b = Rvx::new(
            300.0,
            150.0,
            crate::projection::retail_depth_from_rhw(0.4),
            0.4,
            0xFF44_5566,
            0.75,
            0.5,
        );
        let c = Rvx::new(
            250.0,
            200.0,
            crate::projection::retail_depth_from_rhw(0.2),
            0.2,
            0xFF77_8899,
            1.0,
            0.75,
        );
        let out = clip_rvx_triangle_retail_order(&a, &b, &c, w, h);
        assert_eq!(out.len(), 3);
        for (got, want) in out.iter().zip([a, b, c]) {
            assert_eq!(got.x.to_bits(), want.x.to_bits());
            assert_eq!(got.y.to_bits(), want.y.to_bits());
            assert_eq!(got.z.to_bits(), want.z.to_bits());
            assert_eq!(got.rhw.to_bits(), want.rhw.to_bits());
            assert_eq!(got.color, want.color);
            assert_eq!(got.specular, want.specular);
            assert_eq!(got.u.to_bits(), want.u.to_bits());
            assert_eq!(got.v.to_bits(), want.v.to_bits());
        }
    }

    fn horizon_v(x: f32, y: f32) -> Rvx {
        Rvx::new(x, y, 0.5, 1.0, 0xFFFF_FFFF, 0.0, 0.0)
    }

    #[test]
    fn horizon_front_p0_unique_triangle_and_mixed_children_keep() {
        // obj0 p0 raw (2,2,5,3): unique triangle slots (0,2,3), positive
        // area +471 px^2-equivalent in the capture -> FrontKeep.
        let p0 = vec![
            horizon_v(0.0, 0.0),
            horizon_v(0.0, 0.0),
            horizon_v(10.0, 0.0),
            horizon_v(0.0, 10.0),
        ];
        assert_eq!(
            horizon_front_decision(&p0, 0, &[[0, 2, 3]]),
            HorizonFrontDecision::FrontKeep
        );
        // obj0 p3/p12/p18 and obj5 p2 are mixed-sign child pairs: one
        // positive child is enough to keep the whole polygon.
        let mixed = vec![
            horizon_v(0.0, 0.0),
            horizon_v(10.0, 0.0),
            horizon_v(0.0, 10.0),
            horizon_v(10.0, 0.0),
        ];
        assert_eq!(
            horizon_front_decision(&mixed, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::FrontKeep
        );
    }

    #[test]
    fn horizon_front_all_negative_children_cull() {
        // obj0 p13/p14/p15, obj3/4/6 all polygons, and obj5 p5 all have both
        // retail-oriented child areas <= 0 -> whole-polygon BackCull.
        let negative = vec![
            horizon_v(0.0, 0.0),
            horizon_v(0.0, 10.0),
            horizon_v(10.0, 10.0),
            horizon_v(10.0, 0.0),
        ];
        assert_eq!(
            horizon_front_decision(&negative, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::BackCull
        );
        // Degenerate zero-area children are also not front-facing.
        let collinear = vec![
            horizon_v(0.0, 0.0),
            horizon_v(5.0, 0.0),
            horizon_v(10.0, 0.0),
            horizon_v(15.0, 0.0),
        ];
        assert_eq!(
            horizon_front_decision(&collinear, 0, &[[0, 1, 2], [0, 3, 2]]),
            HorizonFrontDecision::BackCull
        );
    }

    #[test]
    fn horizon_front_guard_keeps_behind_camera_near_cross_and_nonfinite() {
        let negative = || {
            vec![
                horizon_v(0.0, 0.0),
                horizon_v(0.0, 10.0),
                horizon_v(10.0, 10.0),
                horizon_v(10.0, 0.0),
            ]
        };
        // rhw <= 0: behind camera / on camera plane.
        for rhw in [0.0, -0.25] {
            let mut v = negative();
            v[3].rhw = rhw;
            assert_eq!(
                horizon_front_decision(&v, 0, &[[0, 1, 2], [0, 2, 3]]),
                HorizonFrontDecision::GuardKeep,
                "rhw={rhw}"
            );
        }
        // Non-finite vertex fields.
        let mut v = negative();
        v[1].rhw = f32::NAN;
        assert_eq!(
            horizon_front_decision(&v, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::GuardKeep
        );
        let mut v = negative();
        v[2].x = f32::INFINITY;
        assert_eq!(
            horizon_front_decision(&v, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::GuardKeep
        );
        // Near-plane crossing: one vertex has z <= 0 while others are in
        // front.  Even though both child areas are negative, do not cull;
        // hand it to the normal CPU clip.  Same for an all-outside polygon.
        for z in [-0.1, 0.0] {
            let mut v = negative();
            v[1].z = z;
            assert_eq!(
                horizon_front_decision(&v, 0, &[[0, 1, 2], [0, 2, 3]]),
                HorizonFrontDecision::GuardKeep,
                "z={z}"
            );
        }
        let mut outside = negative();
        for v in &mut outside {
            v.z = -0.5;
        }
        assert_eq!(
            horizon_front_decision(&outside, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::GuardKeep
        );
        // Overflowing projected area is also not trusted for a cull.
        let huge = vec![
            horizon_v(0.0, 0.0),
            horizon_v(0.0, 3.0e38),
            horizon_v(3.0e38, 3.0e38),
            horizon_v(3.0e38, 0.0),
        ];
        assert_eq!(
            horizon_front_decision(&huge, 0, &[[0, 1, 2], [0, 2, 3]]),
            HorizonFrontDecision::GuardKeep
        );
    }
    #[test]
    fn frd_quad_exact_r553_z_common_and_bypass_rules() {
        let w = 960.0;
        let h = 540.0;
        let back = [
            (378.9966, 224.9283),
            (294.68622, 223.48904),
            (287.60605, 217.98698),
            (374.91583, 221.53677),
        ];
        let mk = |p: &[(f32, f32)], rhw: f32| -> [Rvx; 4] {
            [
                Rvx::new(p[0].0, p[0].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[1].0, p[1].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[2].0, p[2].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[3].0, p[3].1, 0.5, rhw, 0, 0.0, 0.0),
            ]
        };
        // w=1/rhw: main500 passes at 500, fails at 501; mirror150 passes150 fails151.
        let r500 = 1.0 / 500.0;
        let r501 = 1.0 / 501.0;
        let r150 = 1.0 / 150.0;
        let r151 = 1.0 / 151.0;
        let v = mk(&back, r500);
        assert_eq!(
            frd_quad_exact_decision(v, 0, w, h, 500.0, 0),
            FrdQuadDecision::SkipBack
        );
        let v = mk(&back, r501);
        assert_eq!(
            frd_quad_exact_decision(v, 0, w, h, 500.0, 0),
            FrdQuadDecision::SkipZ
        );
        let v = mk(&back, r150);
        assert_eq!(
            frd_quad_exact_decision(v, 0, w, h, 150.0, 1),
            FrdQuadDecision::EmitFront
        );
        let v = mk(&back, r151);
        assert_eq!(
            frd_quad_exact_decision(v, 0, w, h, 150.0, 1),
            FrdQuadDecision::SkipZ
        );
        // Common four flags AND nonzero => SKIP before texflags bypass.
        let common = [(10.0, 10.0), (20.0, 10.0), (20.0, 20.0), (10.0, 20.0)];
        let v = mk(&common, r500);
        assert_eq!(
            frd_quad_exact_decision(v, 0x8000, w, h, 500.0, 0),
            FrdQuadDecision::SkipCommon
        );
        // texflags0x8000 bypass emits even both children back.
        let v = mk(&back, r500);
        assert_eq!(
            frd_quad_exact_decision(v, 0x8000, w, h, 500.0, 0),
            FrdQuadDecision::EmitTex8000
        );
        // any vertex byte20 bit0x10 (rhw>=1.0 reconstructs flag16) emits bypass.
        let mut v = mk(&back, r500);
        v[0].rhw = 1.0;
        assert_eq!(frd_quad_byte20_main(v[0], w, h), 16);
        assert_eq!(
            frd_quad_exact_decision(v, 0, w, h, 500.0, 0),
            FrdQuadDecision::EmitTwoSided
        );
    }
    #[test]
    fn frd_quad_exact_r553_winding_modes_zero_area_and_any_front() {
        let (w, h) = (960.0, 540.0);
        let rhw = 1.0 / 118.0;
        let back = [
            (378.9966, 224.9283),
            (294.68622, 223.48904),
            (287.60605, 217.98698),
            (374.91583, 221.53677),
        ];
        let front = [
            (365.03336, 218.5012),
            (271.12238, 218.86224),
            (262.38757, 219.25797),
            (359.69174, 218.58679),
        ];
        let mixed = [
            (370.32294, 218.95782),
            (280.17792, 218.33084),
            (271.12238, 218.86224),
            (365.03336, 218.5012),
        ];
        let mk = |p: &[(f32, f32)]| -> [Rvx; 4] {
            [
                Rvx::new(p[0].0, p[0].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[1].0, p[1].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[2].0, p[2].1, 0.5, rhw, 0, 0.0, 0.0),
                Rvx::new(p[3].0, p[3].1, 0.5, rhw, 0, 0.0, 0.0),
            ]
        };
        // both-back: mode0 culls, mirror mode1 emits.
        assert_eq!(
            frd_quad_exact_decision(mk(&back), 0, w, h, 500.0, 0),
            FrdQuadDecision::SkipBack
        );
        assert_eq!(
            frd_quad_exact_decision(mk(&back), 0, w, h, 150.0, 1),
            FrdQuadDecision::EmitFront
        );
        // both-front: mode0 emits, mode1 culls.
        assert_eq!(
            frd_quad_exact_decision(mk(&front), 0, w, h, 500.0, 0),
            FrdQuadDecision::EmitFront
        );
        assert_eq!(
            frd_quad_exact_decision(mk(&front), 0, w, h, 150.0, 1),
            FrdQuadDecision::SkipBack
        );
        // mixed b1=true,b2=false: either mode has a matching child => emit.
        assert_eq!(
            frd_quad_exact_decision(mk(&mixed), 0, w, h, 500.0, 0),
            FrdQuadDecision::EmitFront
        );
        assert_eq!(
            frd_quad_exact_decision(mk(&mixed), 0, w, h, 150.0, 1),
            FrdQuadDecision::EmitFront
        );
        // zero-area comparisons are strict '<' => both false. mode0 false==mode emits; mirror culls.
        let line = [
            (100.0, 100.0),
            (110.0, 100.0),
            (120.0, 100.0),
            (130.0, 100.0),
        ];
        assert_eq!(
            frd_quad_exact_decision(mk(&line), 0, w, h, 500.0, 0),
            FrdQuadDecision::EmitFront
        );
        assert_eq!(
            frd_quad_exact_decision(mk(&line), 0, w, h, 150.0, 1),
            FrdQuadDecision::SkipBack
        );
    }
    #[test]
    fn frd_quad_byte20_main_boundaries() {
        let (w, h) = (960.0, 540.0);
        let mk = |x, y, rhw| Rvx::new(x, y, 0.5, rhw, 0, 0.0, 0.0);
        assert_eq!(frd_quad_byte20_main(mk(-0.01, 100.0, 0.01), w, h), 1);
        assert_eq!(frd_quad_byte20_main(mk(0.0, 100.0, 0.01), w, h), 0);
        assert_eq!(frd_quad_byte20_main(mk(960.01, 100.0, 0.01), w, h), 2);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 29.99, 0.01), w, h), 8);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 30.0, 0.01), w, h), 0);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 510.0, 0.01), w, h), 0);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 510.01, 0.01), w, h), 4);
        assert_eq!(frd_quad_byte20_main(mk(-1.0, -1.0, 0.01), w, h), 9);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 100.0, -0.1), w, h), 16);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 100.0, 1.0), w, h), 16);
        assert_eq!(frd_quad_byte20_main(mk(100.0, 100.0, f32::NAN), w, h), 16);
    }
}
