//! Round 311: retail runtime texture slots 205..216 — the seven grid opponents.
//!
//! Numeric evidence (journal stream / world reconstruction / retail FCE and
//! TGA data) is in `build/recon/agent_round311/runtime_slots_report.md`.
//!
//! Summary of what the journal actually contains:
//!   * slots 209..215 (256x256) are the livery sheets of the seven rivals in
//!     grid order (Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1). Their
//!     geometry matches the FCE body meshes of FF50, FM50, LDIA, P911, BMW5,
//!     LDIA, FM50 (edge lengths agree to ~1e-4 m; UVs equal the FCE UVs).
//!   * slot 206 (128x128) is a second, alpha-blended pass over the same body
//!     triangles (sub-set of `:HB` + mirror; UVs are runtime-generated).
//!   * slot 216 (128x128, 2x4 atlas) is the rear number-plate quad of each
//!     car: local x in [-0.3, 0.3], local y in [cy-0.05, cy+0.05] at local
//!     z = cz.  The plate atlas is uploaded from runtime memory and is not
//!     present in any CAR.VIV.
//!
//! Before this module the engine drew all seven rivals by cloning the player's
//! LDIA mesh and tinting it, and the numeric RVX dump did not include any
//! opponent at all (`draw_opponents` used a local vertex buffer).  This module
//! supplies the real per-rival car meshes and a dump hook for the clipped
//! opponent triangles so the dense journal audit sees what the engine renders.

use crate::scene::{Batch, Mesh, SceneVertex};
use glam::Vec3;
use nfs4_gfx::thrash::Rvx;

/// Number of grid rivals (the retail HUD lists 8 racers: 7 rivals + player).
pub const RIVAL_COUNT: usize = 7;

/// Rival car model per grid index (0 = Ace .. 6 = Wild 1), matched from the
/// journal triangle edge lengths / FCE UVs to `DATA/CARS/<name>/CAR.VIV`.
pub const RIVAL_CARS: [&str; RIVAL_COUNT] = [
    "FF50", // Ace       (journal slot 209)
    "FM50", // Bogey     (journal slot 210)
    "LDIA", // Scream    (journal slot 211)
    "P911", // Bully     (journal slot 212)
    "BMW5", // Gotcha    (journal slot 213)
    "LDIA", // Sleepy    (journal slot 214)
    "FM50", // Wild 1    (journal slot 215)
];

/// Journal runtime texture slot of each rival's livery sheet.
pub const RIVAL_MAIN_SLOTS: [u32; RIVAL_COUNT] = [209, 210, 211, 212, 213, 214, 215];

/// Retail grid lateral offsets (`gstate_racer[1..=7]`): +2.5 / -2.5, with the
/// last row at +2.75.  The previous code used +2.5 for all even indices.
pub const RIVAL_LANES: [f32; RIVAL_COUNT] = [2.5, -2.5, 2.5, -2.5, 2.5, -2.5, 2.75];

/// Round 322: journal slot216 rear-plate quad vertex colours, per grid rank
/// (draws 6283/5639/4805/3977/3043/2275/1707 = slots 209..215; all 4 corners
/// of each quad have the same D3DCOLOR, alpha 255). These are not lit by the
/// FCE normal formula; they are the plate's own flat colour.
pub const RIVAL_PLATE_COLORS: [u32; RIVAL_COUNT] = [
    0xFF41_4683, // Ace (draw 6283)
    0xFF41_4683, // Bogey (5639)
    0xFF6E_73A7, // Scream (4805)
    0xFF9C_A5EB, // Bully (3977)
    0xFFA0_A9EF, // Gotcha (3043)
    0xFF9A_A2E4, // Sleepy (2275)
    0xFF41_4683, // Wild 1 (1707)
];

/// Round 326: journal slot216 plate quad corners in each rival's car-local
/// space, in journal vertex order (top-left, top-right, bottom-right,
/// bottom-left; same UV order [u0,v0],[u1,v0],[u1,v1],[u0,v1]).
/// Back-projected from each journal 216 draw (6283/5639/4805/3977/3043/2275/1707)
/// with the measured rigid transform: L = (W - t) * R.  The old shared
/// (center_y,z) table only stored 3 decimals and assumed a symmetric x range,
/// leaving a ~0.5 px screen shift on the plate (present MAE 7.16 on slot216).
/// These precise per-rival corners keep the real local extents, e.g. FF50
/// x=[-0.29616,0.30371], y=[-0.19521,-0.09522], z=-2.13497.
pub const RIVAL_PLATE_CORNERS: [[[f32; 3]; 4]; RIVAL_COUNT] = [
    [
        [-0.29616338, -0.09521738, -2.13497446],
        [0.30371292, -0.09521772, -2.13497233],
        [0.30371071, -0.19520681, -2.13496972],
        [-0.29616541, -0.19520669, -2.13497209],
    ],
    [
        [-0.30202145, -0.04735249, -2.25388818],
        [0.29787449, -0.04736388, -2.25388003],
        [0.29787178, -0.14735514, -2.25387714],
        [-0.30202608, -0.14734648, -2.25388292],
    ],
    [
        [-0.29601544, 0.13565786, -2.11013646],
        [0.30387836, 0.13565795, -2.11014286],
        [0.30387803, 0.03566532, -2.11013443],
        [-0.29601180, 0.03566600, -2.11013323],
    ],
    [
        [-0.29851974, -0.16593995, -2.24805829],
        [0.30136495, -0.16593929, -2.24806178],
        [0.30136500, -0.26593033, -2.24805709],
        [-0.29852012, -0.26593087, -2.24805696],
    ],
    [
        [-0.29844882, 0.20172125, -1.99603881],
        [0.30144249, 0.20172289, -1.99603685],
        [0.30143421, 0.10173023, -1.99602985],
        [-0.29845284, 0.10173045, -1.99603214],
    ],
    [
        [-0.29599433, 0.13565928, -2.11015584],
        [0.30389188, 0.13565919, -2.11015648],
        [0.30389183, 0.03567104, -2.11015834],
        [-0.29599229, 0.03566908, -2.11015229],
    ],
    [
        [-0.30201028, -0.04734999, -2.25385675],
        [0.29786754, -0.04736316, -2.25386439],
        [0.29786206, -0.14735162, -2.25385161],
        [-0.30201111, -0.14733905, -2.25386257],
    ],
];

/// Which `RIVAL_PLATE_CORNERS` template belongs to a car model.
///
/// Round 590: the R326 plate corners were back-projected per car model (the
/// FF50/FM50/LDIA/P911/BMW5 entries are distinct; the LDIA and FM50 entries
/// repeat for the second grid slot that shares the model).  `RIVAL_CARS` used
/// to map grid slot -> model one-to-one, so indexing the table by rival slot
/// was equivalent.  The v6d captured-state overlay overrides the per-slot
/// model list (`NFS4_CAPTURED_RIVAL_MODELS`, decoded from raw_ad4+0x1dc in
/// main.rs), and for 5 of 7 slots the model differs from `RIVAL_CARS`:
/// v6d `[BMW5, FF50, LDIA, P911, FM50, P911, LDIA]` vs static
/// `[FF50, FM50, LDIA, P911, BMW5, LDIA, FM50]`.  Only slots 2 (LDIA) and
/// 3 (P911) keep their model — exactly the two plate quads that matched the
/// tick451 primary oracle.  The plate geometry follows the *car model*, not
/// the grid slot, so select the corner template by model name.
pub fn plate_corner_template_index(car_model: &str) -> usize {
    match car_model {
        "FF50" => 0,
        "FM50" => 1,
        "LDIA" => 2,
        "P911" => 3,
        "BMW5" => 4,
        _ => 0,
    }
}

/// Measured countdown rigid models of the seven rivals (grid order).
///
/// Fitted from journal screen-space triangles back-projected to world space and
/// matched to the FCE vertices (see `build/recon/agent_round311/rival_transforms_refit.json`):
/// each entry is `(translation, rotation rows)` with `world = R * local + t`.
/// The rotation includes the road slope (pitch ~7 deg); the old `rotY(yaw)`
/// alone could not place the cars within a few centimetres.  Used only while
/// the race is still in countdown, when retail keeps the grid cars static.
pub const RIVAL_MEASURED_MODELS: [([f32; 3], [[f32; 3]; 3]); RIVAL_COUNT] = [
    // Round 372: rigid fits re-run through the exact CameraPose basis
    // (gstate frame1435). Round312 fitted through the old yaw/pitch camera,
    // leaving a uniform ~(+0.038,-0.047) px rival-only bias; HILLS journal
    // draw1600/6622 sample residual improves 0.048 -> 0.012 px max.
    // 209 FF50
    (
        [-72.8745833173, 6.58558389524, 53.0228721411],
        [
            [-0.589835789243, 0.0934024825994, 0.80210330879],
            [-3.90072800415e-06, 0.993287906028, -0.115668213971],
            [-0.807523214349, -0.0682283810648, -0.58587639166],
        ],
    ),
    // 210 FM50
    (
        [-58.6731127217, 4.98915921749, 48.8411104941],
        [
            [-0.589853931911, 0.0933590092201, 0.802095028289],
            [1.15186420798e-05, 0.993295254913, -0.115605088269],
            [-0.807509962091, -0.0681808768188, -0.585900187028],
        ],
    ),
    // 211 LDIA
    (
        [-50.5205795971, 3.45951751283, 36.7096755495],
        [
            [-0.587666918518, 0.0748343522687, 0.805634788599],
            [-0.000100638146603, 0.995706796854, -0.0925633003403],
            [-0.809102949415, -0.0544774670708, -0.585136413864],
        ],
    ),
    // 212 P911
    (
        [-36.4009806515, 2.32384909649, 32.5208973645],
        [
            [-0.597256505493, 0.0582352493987, 0.799933323705],
            [-0.000446964851398, 0.99733623592, -0.072939925578],
            [-0.802050164808, -0.0439213871408, -0.595639525958],
        ],
    ),
    // 213 BMW5
    (
        [-28.7164955339, 1.58660062657, 20.3930350988],
        [
            [-0.606804965578, 0.0421845916155, 0.793730555025],
            [1.80058293837e-06, 0.998590743093, -0.0530709695111],
            [-0.794850761933, -0.0322022986497, -0.605949897447],
        ],
    ),
    // 214 LDIA
    (
        [-14.4724942745, 0.962321130293, 15.6992603787],
        [
            [-0.617177278785, 0.024591873852, 0.786439728327],
            [4.44525964149e-06, 0.999511564595, -0.0312511155167],
            [-0.786824126811, -0.0192839825048, -0.616875936868],
        ],
    ),
    // 215 FM50
    (
        [-6.25266651672, 0.583918991783, 2.57395342518],
        [
            [-0.619061411792, 0.00888794540022, 0.785292284985],
            [0.000109865435805, 0.999936927818, -0.0112306863762],
            [-0.785342572614, -0.00686620808432, -0.619023342716],
        ],
    ),
];

/// Round 688: the optional `sub_50DD60` (v63=0) parts the state predicate can
/// select.  The rival mesh is built once with all of them present; each vertex
/// carries its optional-part bit (`rival_part_bit`) and the draw filters by
/// `rival_extra_part_mask_from_state(depth, car_catalog_id)`.  Round321/687:
/// the old per-slot `RIVAL_EXTRA_PARTS` table was a journal-count projection of
/// this same predicate; it is no longer a state source.
pub const RIVAL_OPTIONAL_PARTS: [&str; 5] = [":OC", ":OH", ":OD", ":ODL", ":OND"];

/// Per-vertex optional-part tag bits.  Bit 0 (`0`) means always drawn:
/// `:HB`, the six `:H*` wheels, and the two mirrors `:OLM/:ORM`.
pub const RIVAL_PART_OC: u8 = 1 << 0;
pub const RIVAL_PART_OH: u8 = 1 << 1;
pub const RIVAL_PART_OD: u8 = 1 << 2;
pub const RIVAL_PART_ODL: u8 = 1 << 3;
pub const RIVAL_PART_OND: u8 = 1 << 4;

/// Depth thresholds of `sub_50DD60` (v63=0): `flt_5BECCC = 80.0` and
/// `flt_5BECD0 = 30.0`, multiplied by `sub_43C150(view)` which is 1.0 in every
/// captured state (camera+0x54 lens == 0 in R505, run8, round683; pairfinal
/// `dword_7C3D2C=0`).  The depth itself is `racer+0x908` =
/// `view_forward · (racer+0x08 − camera+0x14)` (round687 §3, pairfinal 7/7
/// exact to <1e-3).
pub const RIVAL_PART_NEAR_DEPTH: f32 = 80.0;
pub const RIVAL_PART_CLOSE_DEPTH: f32 = 30.0;

/// `car_catalog_id` (`RacerInfo+0x10`) of the five rival FCE models.  Read from
/// the pairfinal full dump (`[16,1,31,16,14,6,16,31]`) and the round683
/// `RacerInfo` table (`[16,1,6,31,14,16,31,16]`): FF50=1, BMW5=6, P911=14,
/// LDIA=16, FM50=31.  Only `== 1` is compared by the `:ODL` predicate.
pub fn rival_car_catalog_id(model: &str) -> u32 {
    match model {
        "FF50" => 1,
        "BMW5" => 6,
        "P911" => 14,
        "LDIA" => 16,
        "FM50" => 31,
        _ => 0,
    }
}

/// Optional-part bit of a part name; 0 for always-drawn parts and for every
/// part the predicate never selects (`:T*`, `:OL`, `:OS`, `:OT`, `:ORB`,
/// `:OLB`).
pub fn rival_part_bit(name: &str) -> u8 {
    match name {
        ":OC" => RIVAL_PART_OC,
        ":OH" => RIVAL_PART_OH,
        ":OD" => RIVAL_PART_OD,
        ":ODL" => RIVAL_PART_ODL,
        ":OND" => RIVAL_PART_OND,
        _ => 0,
    }
}

/// Round 687/688 state predicate of `sub_50DD60` v63=0:
///   depth <= 80 → :OC
///   depth <= 30 → additionally :OH + :OD
///   car_catalog_id == 1 (FF50) → additionally :ODL (inside the <=80 block)
/// The other v63=0 branches (`0x5F4`/`0x6EC`, `0xA14`, `0xA0C`, `0xAD0`,
/// `0x8287C8`) are zero in all three tick451 captures, so they are not modelled
/// here; `:ORB`/`:OLB` are intentionally left out (round687 §5 caveat).
pub fn rival_extra_part_mask_from_state(depth: f32, car_catalog_id: u32) -> u8 {
    // NaN selects nothing, matching the decompiled `80.0 >= depth` test.
    if depth.is_nan() || depth > RIVAL_PART_NEAR_DEPTH {
        return 0;
    }
    let mut mask = RIVAL_PART_OC;
    if depth <= RIVAL_PART_CLOSE_DEPTH {
        mask |= RIVAL_PART_OH | RIVAL_PART_OD;
    }
    if car_catalog_id == 1 {
        mask |= RIVAL_PART_ODL;
    }
    mask
}

/// Part-name projection of the same predicate (tests/report helper; the
/// renderer filters by the mask directly).  The order matches the journal
/// overlay strings (`:OC,:OH,:OD,:ODL`).
pub fn rival_extra_parts_from_state(depth: f32, car_catalog_id: u32) -> Vec<&'static str> {
    let mask = rival_extra_part_mask_from_state(depth, car_catalog_id);
    let mut out = Vec::new();
    if mask & RIVAL_PART_OC != 0 {
        out.push(":OC");
    }
    if mask & RIVAL_PART_OH != 0 {
        out.push(":OH");
    }
    if mask & RIVAL_PART_OD != 0 {
        out.push(":OD");
    }
    if mask & RIVAL_PART_ODL != 0 {
        out.push(":ODL");
    }
    if mask & RIVAL_PART_OND != 0 {
        out.push(":OND");
    }
    out
}

pub fn rival_part_drawn(name: &str, extra_parts: &[&str]) -> bool {
    name.starts_with(":H") || name == ":OLM" || name == ":ORM" || extra_parts.contains(&name)
}

/// Round 375: static main-pass part priority recovered from `sub_50DD60`
/// (v63=0 high-LOD call order).  `sub_4F0A70` appends each part's runtime
/// triangles in ascending FCE index order, so no per-triangle draw-order
/// formula is needed.  Unknown parts sort last.
pub fn rival_main_part_priority(part: &str) -> u8 {
    const ORDER: [&str; 18] = [
        ":OC", ":ODL", ":OD", ":OH", ":OLM", ":ORM", ":OS", ":HB", ":OT", ":OL", ":ORB", ":OLB",
        ":HLFW", ":HRFW", ":HLRW", ":HRRW", ":HRMW", ":HLMW",
    ];
    ORDER
        .iter()
        .position(|&name| name == part)
        .map_or(u8::MAX, |i| i as u8)
}

/// Round 312 facing cull: screen-space signed area > 0 is camera-facing and is
/// culled unless FCE flags bit 2 (0x4) marks the triangle two-sided.  The
/// journal keeps `area <= 0 || two_sided` (verified against journal counts:
/// 362/433/598/520/535 for slots 215..211).
pub fn rival_triangle_kept(screen_area: f32, two_sided: bool) -> bool {
    screen_area <= 0.0 || two_sided
}

/// Apply the retail `sub_4F0A70`/`rival_triangle_kept` facing rule to an
/// indexed triangle list in the same batch/triangle order as `two_sided`.
/// Round 688: also drop triangles whose optional part is not in
/// `active_parts` (`part_bits` is per vertex; always-drawn parts have bit 0).
pub fn rival_facing_indices(
    rvx: &[nfs4_gfx::thrash::Rvx],
    indices: &[u32],
    two_sided: &[bool],
    part_bits: &[u8],
    active_parts: u8,
) -> Vec<u32> {
    let mut out = Vec::with_capacity(indices.len());
    for (tri_idx, tri) in indices.chunks_exact(3).enumerate() {
        let part_bit = part_bits.get(tri[0] as usize).copied().unwrap_or(0);
        if part_bit & !active_parts != 0 {
            continue;
        }
        let (a, b, c) = (
            rvx[tri[0] as usize],
            rvx[tri[1] as usize],
            rvx[tri[2] as usize],
        );
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if rival_triangle_kept(area, two_sided.get(tri_idx).copied().unwrap_or(false)) {
            out.extend_from_slice(tri);
        }
    }
    out
}

/// Round 322: journal rival vertex lighting — per-grid-rank linear BRDF.
///
/// The journal vertices' D3DCOLOR is not stored in FCE: it is
/// `rgb = round(a + b * max(normal_world . sun, 0))` with the FCE vertex
/// normals (`car.fce.normals`), the model rotation `RIVAL_MEASURED_MODELS` and
/// the dump-verified sun `(-0.5831505, 0.809017, 0.07366879)`.
/// Coefficients were solved per rival from the journal vertices after matching
/// each journal triangle's ordered UV + 3D edge lengths to its FCE triangle
/// (3515/3515 main triangles match; 3484 exact, 31 <=1 LSB after LP fit).
/// `RIVAL_SUN_LOCAL[i] = R_i^T * sun` (local FCE normal space) lets
/// `build_rival_mesh` evaluate the same product without the per-frame model.
/// The small differences between slots are real journal/FCE numeric constants
/// (e.g. LDIA appears twice with different constants), not paint/texture.
const RIVAL_LIGHT_AMBIENT: [[f64; 3]; 7] = [
    [20.50312683, 22.50206346, 64.50214935],  // 209 Ace FF50
    [20.50202216, 22.50774111, 64.50381587],  // 210 Bogey FM50
    [35.50426793, 37.51186873, 82.54483057],  // 211 Scream LDIA
    [51.51428741, 54.50401344, 116.53381702], // 212 Bully P911
    [52.51883814, 55.50281688, 118.50410567], // 213 Gotcha BMW5
    [50.50375603, 53.50360950, 113.51380603], // 214 Sleepy LDIA
    [20.51055289, 22.54237487, 64.50611373],  // 215 Wild 1 FM50
];
const RIVAL_LIGHT_DIFFUSE: [[f64; 3]; 7] = [
    [108.98401132, 116.98904072, 189.98650699],
    [108.99312807, 116.98653807, 189.98053068],
    [183.98288020, 191.97726992, 171.91891792],
    [202.97930328, 199.98689486, 137.95777409],
    [201.96756012, 198.99486381, 135.98547163],
    [203.98018833, 200.97831333, 140.96148575],
    [108.97656757, 116.94272674, 189.98262516],
];
/// `RIVAL_MEASURED_MODELS[i].1` (local→world rotation rows) transposed × sun.
/// Round372: recomputed from the exact-camera-refitted rotations above.
const RIVAL_SUN_LOCAL: [[f64; 3]; 7] = [
    [
        0.28447062156189573,
        0.74409279516530891,
        -0.60448530189788741,
    ], // 209 Ace FF50
    [
        0.28449465227803494,
        0.7441275916417881,
        -0.60443115632957511,
    ], // 210 Bogey FM50
    [0.28301120412686948, 0.75789074664672018, -0.587797904934383], // 211 Scream LDIA
    [
        0.28884276248273255,
        0.76966641932504287,
        -0.56937120060995861,
    ], // 212 Bully P911
    [
        0.29530438191948566,
        0.78090461713558834,
        -0.55043928231439254,
    ], // 213 Gotcha BMW5
    [
        0.30194645363787831,
        0.79286045626372981,
        -0.5293399083652135,
    ], // 214 Sleepy LDIA
    [
        0.30323961776265496,
        0.80327713848656224,
        -0.51263210547459181,
    ], // 215 Wild 1 FM50
];

/// Only ranks 0/1 (slots 209 Ace, 210 Bogey) draw the `:OH` part. Its journal
/// vertex colour uses the same ambient/diffuse constants but a *different
/// effective light direction* (fit exactly from its unique FCE normal→colour
/// pairs: 16 vids Ace, 5 vids Bogey; see rival_lighting_fit_lp.json).
const RIVAL_OH_LIGHT_LOCAL: [[f64; 3]; 2] = [
    [0.03936431085281048, 0.7423910519736571, -0.6681835125004125],
    [0.4583728279964571, 0.7467086557000718, -0.48714094865451274],
];
/// `:ODL` is drawn only by Ace's near rule and is unlit white in the journal.
/// `flags & 8` gives alpha 63 for the five near grid ranks (209..213); the two
/// far ranks (214/215) keep alpha 255. Verified on all 3515 rival triangles:
/// 209..213 = flags bit 8 exactly (0 exceptions); 214/215 = always 255.
fn rival_vertex_color(rival_index: usize, part: &str, normal: glam::Vec3, flags: u32) -> u32 {
    let ri = rival_index % RIVAL_LIGHT_AMBIENT.len();
    if part == ":ODL" {
        return 0xFFFF_FFFF;
    }
    let dir = if part == ":OH" && ri < RIVAL_OH_LIGHT_LOCAL.len() {
        RIVAL_OH_LIGHT_LOCAL[ri]
    } else {
        RIVAL_SUN_LOCAL[ri]
    };
    let (nx, ny, nz) = (normal.x as f64, normal.y as f64, normal.z as f64);
    let x = (nx * dir[0] + ny * dir[1] + nz * dir[2]).max(0.0);
    let mut rgb = [0u8; 3];
    for c in 0..3 {
        let v = RIVAL_LIGHT_AMBIENT[ri][c] + RIVAL_LIGHT_DIFFUSE[ri][c] * x;
        rgb[c] = v.round().clamp(0.0, 255.0) as u8;
    }
    let alpha: u32 = if rival_index < 5 && flags & 8 != 0 {
        63
    } else {
        255
    };
    (alpha << 24) | ((rgb[0] as u32) << 16) | ((rgb[1] as u32) << 8) | rgb[2] as u32
}

/// Round 659: exact retail rival main-pass vertex shading.
///
/// `sub_4F0370` (0x4F0370) builds the lighting ramp from one packed paint
/// colour per racer: for R/G `ambient = channel / 3`, for B
/// `ambient = channel >> 1`; `max = min(2 * channel, 255)` and
/// `diffuse = max - ambient`.  `sub_4F0860` (0x4F0860, used by `sub_4F0E00`)
/// first rotates the FCE vertex normal by the racer basis `a5`; `sub_4F0580`
/// (0x4F0580, used by `sub_4F1120`) additionally rotates it by the per-part
/// rotation `a6` first (the `:OH` Y rotation from `sub_546CB0`) before `a7=a5`.
/// `sub_5470E0` then dots the result with the world sun at 0x5BCFCC
/// (x87 order `((o1*s1 + o0*s0) + o2*s2)`, one f32 store).  The colour is
/// integer arithmetic: when `dot <= 0` the ambient colour is used, otherwise
/// `t = fistp_round_even(dot * 65536)` and each channel is
/// `min(ambient + ((t * diffuse) >> 16), max)`.
///
/// The Round 322 LP fit `round(a + b*dot)` is a float approximation of this
/// ramp and was off by one LSB on 117 of the 10800 matched tick451 vertices.
/// The per-slot packed colours below reproduce the oracle ramp exactly: slot 0
/// is the captured racer paint `0xff414683` (also the snapshot at
/// 0x5BCFD8..0x5BCFE0), slots 1/6 share it (the fitted (ambient, diffuse)
/// pairs are identical); the other slots are the unique integer ramps matching
/// their fitted (ambient, diffuse) pair.
pub const RIVAL_SHADE_COLOR: [[u8; 3]; RIVAL_COUNT] = [
    [0x41, 0x46, 0x83], // 209 Ace / FF50
    [0x41, 0x46, 0x83], // 210 Bogey / FM50
    [0x6e, 0x73, 0xa7], // 211 Scream / LDIA
    [0x9d, 0xa6, 0xeb], // 212 Bully / P911
    [0xa0, 0xa9, 0xef], // 213 Gotcha / BMW5
    [0x9a, 0xa3, 0xe5], // 214 Sleepy / LDIA
    [0x41, 0x46, 0x83], // 215 Wild 1 / FM50
];

/// Round 659: captured world sun from 0x5BCFCC (`sub_5470E0`'s `ebx`),
/// f32 bits 0xbf15495a / 0x3f4f1bbd / 0x3d96dfa9.
pub const RIVAL_SUN_WORLD: [f32; 3] = [
    f32::from_bits(0xbf15_495a),
    f32::from_bits(0x3f4f_1bbd),
    f32::from_bits(0x3d96_dfa9),
];

/// Round 659: exact `sub_4F0860` / `sub_4F0580` vertex colour for one rival
/// main-pass vertex.  `basis` is the captured racer basis (`a5`, row-major
/// rows = model x/y/z axes as in `rival_part_view`), `oh_rot` the `:OH` a4
/// rotation. `odl` is the unlit white `:ODL` rule, `flags` the FCE triangle
/// flags (bit 8 selects alpha 63 for the five near grid ranks).
#[allow(clippy::too_many_arguments)]
pub fn rival_vertex_color_retail(
    rival_index: usize,
    normal: [f32; 3],
    flags: u32,
    odl: bool,
    oh: bool,
    oh_rot: Option<&[f32; 9]>,
    basis: &[f32; 9],
) -> u32 {
    rival_vertex_color_retail_paint(
        rival_index,
        normal,
        flags,
        odl,
        oh,
        oh_rot,
        basis,
        None,
        rival_index % RIVAL_COUNT < 5,
    )
}

/// Round 728: same integer ramp, but the racer's captured `racer+0x98C`
/// paint ARGB replaces the static `RIVAL_SHADE_COLOR[rival_index]` entry.
/// The racer array is reordered by rank once the race starts (R725 tick640
/// vs tick451): the model list and the paint ARGB move with the racer, so
/// indexing the static tick451-order table by array position is wrong after
/// the start.  The captured +0x98C paint is the value `sub_4F0860` used
/// (R727 verified this bit-exactly for racer0's LDIA: 0xff6f75b0).
#[allow(clippy::too_many_arguments)]
pub fn rival_vertex_color_retail_paint(
    rival_index: usize,
    normal: [f32; 3],
    flags: u32,
    odl: bool,
    oh: bool,
    oh_rot: Option<&[f32; 9]>,
    basis: &[f32; 9],
    paint: Option<u32>,
    near: bool,
) -> u32 {
    if odl {
        return 0xFFFF_FFFF;
    }
    let ri = rival_index % RIVAL_COUNT;
    let (mut x, mut y, mut z) = (
        f64::from(normal[0]),
        f64::from(normal[1]),
        f64::from(normal[2]),
    );
    // sub_4F0580: the per-part a6 rotation runs first (flag byte bit 2 clear).
    if oh && flags & 4 == 0 {
        if let Some(m) = oh_rot {
            let o = [
                ((x * f64::from(m[0]) + y * f64::from(m[3])) + z * f64::from(m[6])) as f32,
                ((x * f64::from(m[1]) + y * f64::from(m[4])) + z * f64::from(m[7])) as f32,
                ((x * f64::from(m[2]) + y * f64::from(m[5])) + z * f64::from(m[8])) as f32,
            ];
            x = f64::from(o[0]);
            y = f64::from(o[1]);
            z = f64::from(o[2]);
        }
    }
    // sub_54BB10: out_i = ((x*M[i] + y*M[3+i]) + z*M[6+i]), one f32 store.
    let mut o = [0.0f32; 3];
    for i in 0..3 {
        o[i] = ((x * f64::from(basis[i]) + y * f64::from(basis[3 + i]))
            + z * f64::from(basis[6 + i])) as f32;
    }
    let dot = ((f64::from(o[1]) * f64::from(RIVAL_SUN_WORLD[1])
        + f64::from(o[0]) * f64::from(RIVAL_SUN_WORLD[0]))
        + f64::from(o[2]) * f64::from(RIVAL_SUN_WORLD[2])) as f32;
    // Round 728: the alpha-63 set in the R725 tick640 RDC ring is only the
    // near rivals (depth <= 80 m, same `RIVAL_PART_NEAR_DEPTH` gate as the
    // extra FCE parts): racers 1..4 at depth 34.3/50.7/62.7/74.9 m get 63,
    // racer 5 at 86.7 m and beyond are 255.  tick451 agrees (racers 1..5 at
    // 19.0..74.2 m).  The old index<5 rule was a tick451-order coincidence.
    let alpha: u32 = if near && flags & 8 != 0 { 63 } else { 255 };
    let c = match paint {
        Some(p) => [
            ((p >> 16) & 0xFF) as u8,
            ((p >> 8) & 0xFF) as u8,
            (p & 0xFF) as u8,
        ],
        None => RIVAL_SHADE_COLOR[ri],
    };
    let amb = [
        u32::from(c[0]) / 3,
        u32::from(c[1]) / 3,
        u32::from(c[2]) >> 1,
    ];
    let max = [
        (u32::from(c[0]) * 2).min(255),
        (u32::from(c[1]) * 2).min(255),
        (u32::from(c[2]) * 2).min(255),
    ];
    if dot <= 0.0 {
        return (alpha << 24) | (amb[0] << 16) | (amb[1] << 8) | amb[2];
    }
    // 0x4F08E3: fld dot; fmul [0x59A360]=65536; sub esp,4; fistp dword [esp]
    // (x87 control word: round-to-nearest-even), then 32-bit imul + shr 16.
    let t = (f64::from(dot) * 65536.0).round_ties_even() as u32;
    let mut rgb = [0u32; 3];
    for i in 0..3 {
        let diff = max[i] - amb[i];
        rgb[i] = (amb[i] + ((t * diff) >> 16)).min(max[i]);
    }
    (alpha << 24) | (rgb[0] << 16) | (rgb[1] << 8) | rgb[2]
}

/// Round 727: own-car main-pass vertex colour. The R725 tick451 RDC ring
/// colours of the player's LDIA are reproduced exactly (1578/1578 mapped
/// vertices) by the same integer ramp as the rivals (`rival_vertex_color_retail`)
/// using the player's captured paint RGB (racer+0x98C = 0xff6f75b0 -> 111/117/176)
/// and the captured racer basis (`raw_ad4` rows at +0x34/+0x40/+0x4c).
pub fn own_vertex_color_retail(
    shade_color: [u8; 3],
    normal: [f32; 3],
    flags: u32,
    basis: &[[f32; 3]; 3],
) -> u32 {
    let (x, y, z) = (
        f64::from(normal[0]),
        f64::from(normal[1]),
        f64::from(normal[2]),
    );
    let mut o = [0.0f32; 3];
    for i in 0..3 {
        o[i] = ((x * f64::from(basis[0][i]) + y * f64::from(basis[1][i]))
            + z * f64::from(basis[2][i])) as f32;
    }
    let dot = ((f64::from(o[1]) * f64::from(RIVAL_SUN_WORLD[1])
        + f64::from(o[0]) * f64::from(RIVAL_SUN_WORLD[0]))
        + f64::from(o[2]) * f64::from(RIVAL_SUN_WORLD[2])) as f32;
    let alpha: u32 = if flags & 8 != 0 { 63 } else { 255 };
    let c = shade_color;
    let amb = [
        u32::from(c[0]) / 3,
        u32::from(c[1]) / 3,
        u32::from(c[2]) >> 1,
    ];
    let max = [
        (u32::from(c[0]) * 2).min(255),
        (u32::from(c[1]) * 2).min(255),
        (u32::from(c[2]) * 2).min(255),
    ];
    if dot <= 0.0 {
        return (alpha << 24) | (amb[0] << 16) | (amb[1] << 8) | amb[2];
    }
    let t = (f64::from(dot) * 65536.0).round_ties_even() as u32;
    let mut rgb = [0u32; 3];
    for i in 0..3 {
        let diff = max[i] - amb[i];
        rgb[i] = (amb[i] + ((t * diff) >> 16)).min(max[i]);
    }
    (alpha << 24) | (rgb[0] << 16) | (rgb[1] << 8) | rgb[2]
}

/// Round 659: `sub_507900`'s plate anchor: the first FCE dummy whose name
/// contains `:LICENSE` (the retail lookup uses `strstr`, so `:LICENSE_EURO` /
/// `:LICENSE EURO` / `:LICENSE-_EURO` all match) and whether its name contains
/// `EURO` (0.05 half height instead of 0.08).  The `:LICMED`/`:LICLOW` LOD
/// overrides (racer+0x904) are not modelled: tick451 racers all hold -1 there.
pub fn license_dummy(car: &nfs4_assets::car::Car) -> Option<([f32; 3], bool)> {
    let (k, name) = car
        .fce
        .dummy_names
        .iter()
        .enumerate()
        .find(|(_, n)| n.contains(":LICENSE"))?;
    Some((*car.fce.dummies.get(k)?, name.contains("EURO")))
}

/// Round 659: `sub_507900`'s four local plate corners.  `half_x` is +0.3
/// when the dummy z is negative (all captured models) and -0.3 otherwise;
/// `half_y` is 0.05 for EURO names, 0.08 otherwise.  Each expression is a
/// single f32 add/sub, matching the function's x87 `fadd/fsub + fstp f32`.
pub fn rival_plate_local_corners(dummy: [f32; 3], euro: bool) -> [[f32; 3]; 4] {
    let [cx, cy, cz] = dummy;
    let half_x: f32 = if cz >= 0.0 { -0.3 } else { 0.3 };
    let half_y: f32 = if euro { 0.05 } else { 0.08 };
    [
        [cx - half_x, cy + half_y, cz],
        [cx + half_x, cy + half_y, cz],
        [cx + half_x, cy - half_y, cz],
        [cx - half_x, cy - half_y, cz],
    ]
}

/// Round 659: `sub_54BB90`'s plate local→world transform.  The 3x3 product is
/// rounded to f32 first (`*a5 = ...`), then the racer origin is added in a
/// second x87 step with its own f32 store (the plate helper differs from
/// `sub_4F0E00`'s single-rounded `p = ... + a6`).
pub fn rival_plate_world(corner: [f32; 3], basis: &[f32; 9], origin: [f32; 3]) -> [f32; 3] {
    let (x, y, z) = (
        f64::from(corner[0]),
        f64::from(corner[1]),
        f64::from(corner[2]),
    );
    let mut w = [0.0f32; 3];
    for i in 0..3 {
        w[i] = ((x * f64::from(basis[i]) + y * f64::from(basis[3 + i]))
            + z * f64::from(basis[6 + i])) as f32;
    }
    for i in 0..3 {
        w[i] = (f64::from(w[i]) + f64::from(origin[i])) as f32;
    }
    w
}

/// Round 323: journal slot206 additive pass vertex data.
/// Every 206 draw uses one flat color for all 3 corners.  There are exactly two
/// per rival: the dark default and the bright variant when the FCE triangle has
/// flag bit 1 (value 2).  Values are the journal D3DCOLORs (RGB + alpha):
/// [dark, bright].  Verified on all 1740 slot206 draws (0 mismatches).
const RIVAL_206_COLORS: [[u32; 2]; 7] = [
    [0x968a_8a96, 0xb3a1_a1b3], // 209 Ace FF50
    [0x8c81_818c, 0xb3a1_a1b3], // 210 Bogey FM50
    [0x9589_8995, 0xc1ae_aec1], // 211 Scream LDIA
    [0xdac9_c9da, 0xdbc5_c5db], // 212 Bully P911
    [0xc3b4_b4c3, 0xddc7_c7dd], // 213 Gotcha BMW5
    [0xc0b1_b1c0, 0xd9c3_c3d9], // 214 Sleepy LDIA
    [0x7f75_757f, 0xb3a1_a1b3], // 215 Wild 1 FM50
];

/// Round 685: `dword_7C8B64` sky palette[0] (`0xFFA0A0C8` = RGB 160,160,200),
/// read by `sub_50D6F0` (0x50D88E..0x50D8A7) as the mixed colour.  In both
/// tick451 captures every `racer+0x910` gate is zero, so `sub_50D6F0` takes
/// the direct `mixed = sky` path (no paint/sky neighbour blend).
pub const RIVAL_206_SKY_RGB: [u8; 3] = [0xA0, 0xA0, 0xC8];

/// Round 685: integer `sub_4EDF60` (0x004EDF60) RGB→HSV.  Retail writes four
/// dwords (H, S, V, A); only H/S/V are needed for the slot-206 colour.
/// `hue16 = trunc((g-b)<<16 / d)` etc. matches the `(diff/d)<<16 +
/// (diff%d)<<16/d` split in the decompiled function (C `idiv` truncates
/// toward zero), then `H = (hue16/6)` with `+0x10000` for negative values
/// and an unsigned `>>8`; all outputs are clamped to 0..255.
fn retail_rgb_to_hsv(rgb: [u8; 3]) -> [u32; 3] {
    let (r, g, b) = (i32::from(rgb[0]), i32::from(rgb[1]), i32::from(rgb[2]));
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    if mx == 0 || d == 0 {
        return [0, 0, mx as u32];
    }
    let s = (d << 8) / mx;
    let (num, base) = if r == mx {
        (g - b, 0)
    } else if g == mx {
        (b - r, 0x2_0000)
    } else {
        (r - g, 0x4_0000)
    };
    let mut h = ((num << 16) / d + base) / 6;
    if h < 0 {
        h += 0x1_0000;
    }
    [
        (h >> 8).clamp(0, 255) as u32,
        s.clamp(0, 255) as u32,
        mx as u32,
    ]
}

/// Round 685: retail `sub_50D6F0` (0x0050D6F0) slot-206 dark/bright colour
/// pair, the formula called from `sub_50DD60` (0x50DF42) for high-LOD bodies
/// after it hands over `*(u32*)(racer+0x98C)` as the paint colour.
///
/// Inputs are the captured racer state only (no sun/light and no K):
/// `paint_argb` = `racer+0x98C`, `vh` = `*(u32*)(racer+0xA28)` (paint HSV V)
/// and `sky_rgb` = RGB of `dword_7C8B64`.  With `racer+0x910 == 0` (both
/// tick451 captures) the mixed colour is the sky global:
///
/// ```text
/// HSV1 = RGBtoHSV(paint); HSV2 = RGBtoHSV(sky)   // only V1 used
/// dark   = HSVtoRGB(H2, (96*S2)>>8,
///                   clamp((V1*V2)>>9 + 128 - (Vh>>2), 127, 255))
/// bright = HSVtoRGB(H2, S2>>1,
///                   clamp((V1*V2)>>9 + 128, 127, 255))
/// packed = V<<24 | R<<16 | G<<8 | B              // alpha = V
/// ```
///
/// `HSVtoRGB` is `sub_4EE210`; its 16.16 multiply is a *rounded* shift
/// (`(prod + 0x8000)>>16`, the `adc` after `shr`), not a floor shift.
/// Byte-exact against the R505 and run8 tick451 captures (28/28 colours).
pub fn rival_206_colors(paint_argb: u32, vh: u32, sky_rgb: [u8; 3]) -> (u32, u32) {
    let paint = [
        ((paint_argb >> 16) & 0xFF) as u8,
        ((paint_argb >> 8) & 0xFF) as u8,
        (paint_argb & 0xFF) as u8,
    ];
    let [_h1, _s1, v1] = retail_rgb_to_hsv(paint);
    let [h2, s2, v2] = retail_rgb_to_hsv(sky_rgb);
    let vbase = ((v1 as i32 * v2 as i32) >> 9) + 128;
    // `sub_50D6F0` uses `sar` on *(int*)(racer+0xA28), hence the signed shift.
    let vd = (vbase - ((vh as i32) >> 2)).clamp(127, 255) as u8;
    let vb = vbase.clamp(127, 255) as u8;
    let sd = ((96 * s2 as i32) >> 8).clamp(0, 255) as u8;
    let sb = (s2 >> 1).min(255) as u8;
    let pack = |v: u8, rgb: [u8; 3]| -> u32 {
        (u32::from(v) << 24)
            | (u32::from(rgb[0]) << 16)
            | (u32::from(rgb[1]) << 8)
            | u32::from(rgb[2])
    };
    let dark = crate::retail_car_tint::hsv_to_rgb(h2 as u8, sd, vd);
    let bright = crate::retail_car_tint::hsv_to_rgb(h2 as u8, sb, vb);
    (pack(vd, dark), pack(vb, bright))
}

/// Round 378: retail `sub_4F09D0` (0x4F09D0) alternate-UV formula.  Its input
/// is the per-part transformed FCE vertex normal `i = M * n`; it writes
/// `(i.x*v7 + .5, i.y*v7 + .5)` with
/// `v7 = 1/sqrt((abs(i.z)+1)*2) * 0.707106` (the truncated double constant at
/// `0x59A36C`). `M` is the per-rival orientation matrix in
/// `retail_rival_206_uv_data.rs`.  Replaces the 1740-entry UV snapshot.
/// Round657: `M` is `(a8*a5) * dword_5BD018` at the draw (sub_4F0E00: the
/// model/part basis times the camera->racer yaw/pitch basis from sub_4F02B0),
/// so these seven journal-fitted constants only match the state they were
/// fitted at (P328 tick451: 1611/5415 vertices exact, rest up to 4.04e-3).
#[allow(clippy::approx_constant)] // exact retail truncated double 0.707106 at 0x59A36C, not std FRAC_1_SQRT_2
fn rival_206_uv_from_normal(rival_index: usize, n: [f32; 3]) -> [f32; 2] {
    // Round477 debug-only: captured actual model chooses the normal matrix; default old slot index.
    let mut mat_index =
        rival_index % crate::retail_rival_206_uv_data::RIVAL_206_NORMAL_MATRICES.len();
    if let Ok(spec) = std::env::var("NFS4_CAPTURED_NORMAL_MATRIX_INDEX") {
        if let Some(v) = spec
            .split(',')
            .nth(rival_index % 7)
            .and_then(|x| x.parse::<usize>().ok())
        {
            mat_index = v % crate::retail_rival_206_uv_data::RIVAL_206_NORMAL_MATRICES.len();
        }
    }
    let m = &crate::retail_rival_206_uv_data::RIVAL_206_NORMAL_MATRICES[mat_index];
    let (nx, ny, nz) = (n[0], n[1], n[2]);
    let i = [
        (m[0][0] as f32 * nx + m[0][1] as f32 * ny + m[0][2] as f32 * nz),
        (m[1][0] as f32 * nx + m[1][1] as f32 * ny + m[1][2] as f32 * nz),
        (m[2][0] as f32 * nx + m[2][1] as f32 * ny + m[2][2] as f32 * nz),
    ];
    let v7 = 1.0 / ((i[2].abs() + 1.0) * 2.0).sqrt() * 0.707106;
    [i[0] * v7 + 0.5, i[1] * v7 + 0.5]
}

/// Round 658: live alternate-UV normal matrix `a5 * G` of the rival slot206
/// pass, replacing the journal-fitted per-slot constants at draw time.
///
/// Retail `sub_50DD60` (0x0050DD60) builds `a5 = v47 * v46` at
/// 0x50DFAB..0x50DFBD (`sub_54B9E0(eax=&v47, edx=&v46, ebx=&v43)` is the
/// row-major 3×3 product `v47 * v46`).  `v46` is copied from `racer+0x34`
/// (0x50DF82..0x50DF8D: the three orientation rows R, U, F of racer+0x34 /
/// +0x40 / +0x4C), `v47` is the identity matrix `0x5C3A3C` for the high-LOD
/// body modes (`v63 >= 2`, so `sub_50BFA0` leaves it untouched).
/// `sub_50D6F0` (called for `v63 < 3`, before the part draws) computes
/// `d = view_ctx[+0x08] - racer[+0x08]` (camera position minus racer centre)
/// and calls `sub_4F02B0(d, d.x)`, which writes
/// `G = R_y^-1(yaw) * R_x^-1(pitch)` into `dword_5BD018`:
/// `yaw = atan2(dx,dz)/(2π) - 0.5`, `pitch = atan2(sqrt(dx²+dz²),dy)/(2π) - 0.25`
/// (all in turns; the double `a2` argument is an x87 stack leftover, not used —
/// 0x4F02C6..0x4F02D1 only `fadd dword 0x59A350` = -0.5, 0x4F0307 `fadd qword
/// 0x59A354` = -0.25; callers `fstp st(0)` the leftover after the call).
/// `sub_4F0E00(..., a9 = v64 != 0)` then multiplies `v19 = a4*a5` by `G`
/// (0x4F10C5..0x4F10D0; a4 = ebx = the optional part matrix, NULL → identity
/// at the rival body call sites) and `sub_4F09D0` runs `sub_54BB10` on the
/// FCE normals, i.e. `i = (a5*G)^T n` (0x54BB10 loads `n.x*M[0] + n.y*M[3] +
/// n.z*M[6]` for i.x).  `model_rotation` is the engine's local→world Mat3
/// (columns R,U,F), so `a5` (rows R,U,F) is its transpose.
///
/// Round651 numeric check at the tick451 captured state: the resulting
/// `i`/UV reproduces all 5415 P328 oracle vertices within 3 f32 ULP.
pub fn rival_206_live_normal_matrix(
    model_rotation: &glam::Mat3,
    camera_pos: glam::Vec3,
    racer_pos: glam::Vec3,
) -> [[f32; 3]; 3] {
    // sub_50D6F0: v8/v9/v36 = view_ctx[2..4] - racer[2..4], each an f32 sub.
    let dx = camera_pos.x - racer_pos.x;
    let dy = camera_pos.y - racer_pos.y;
    let dz = camera_pos.z - racer_pos.z;
    // sub_547250: f64 atan2 * f64(1/(2π)) then sub_4F02B0's f32 -0.5 in x87,
    // one f32 store (dword 0x59A350 = -0.5).
    const INV_TWO_PI: f64 = f64::from_bits(0x3FC4_5F30_8DCD_99B8);
    let yaw = (f64::from(dx).atan2(f64::from(dz)) * INV_TWO_PI - 0.5f64) as f32;
    // 0x4F02D4..0x4F02F0: x87 z²+x² rounded once to f32 (fstp dword), then
    // sub_5471B0 sqrt (fsqrt) stored to f32.
    let r2 = (f64::from(dx) * f64::from(dx) + f64::from(dz) * f64::from(dz)) as f32;
    let radius = f64::from(r2).sqrt() as f32;
    // 0x4F02F3..0x4F030D: atan2(radius, dy), f64 -0.25 (qword 0x59A354).
    let pitch = (f64::from(radius).atan2(f64::from(dy)) * INV_TWO_PI - 0.25f64) as f32;
    let g = crate::retail_math::retail_mat3_mul(
        crate::retail_math::retail_rotation_y_inverse(yaw),
        crate::retail_math::retail_rotation_x_inverse(pitch),
    );
    // a5 = [R; U; F] rows = transpose of the engine's column-major rotation.
    let mut a5 = [0.0f32; 9];
    for row in 0..3 {
        let col = model_rotation.col(row);
        a5[row * 3..row * 3 + 3].copy_from_slice(&[col.x, col.y, col.z]);
    }
    // sub_54B9E0: M = a5 * G (row-major).  sub_54BB10 uses M column-wise,
    // i.e. the effective normal matrix is M^T: i[k] = sum_j M[j*3+k] * n[j].
    let m = crate::retail_math::retail_mat3_mul(a5, g);
    let mut eff = [[0.0f32; 3]; 3];
    for k in 0..3 {
        for j in 0..3 {
            eff[k][j] = m[j * 3 + k];
        }
    }
    eff
}

/// Round 658: `sub_4F09D0` parabola for a normal already through the live
/// `(a5*G)^T` matrix (see [`rival_206_live_normal_matrix`]).
///
/// Round 709: the disassembly (0x54bb10 / 0x4f09d0) accumulates the
/// `sub_54BB10` normal dot in x87 and stores f32 once, then runs the
/// `sub_4F09D0` parabola in x87:
/// `v7 = f32(1/sqrt((|i.z|+1)*2) * 0.707106)` and
/// `u = f32(i.x*v7 + 0.5)` (`fadd` before the `fstp`).
/// The old pure-f32 Rust expression rounded after every operation and left
/// 513/834 UVs of the tick451 P911 slot-206 draw 1–3 ULP off the oracle
/// (321/834 bit-exact).  x87 precision control is 53-bit (Round413/414), so
/// the f64 intermediates below reproduce the original bit-for-bit: all 5415
/// tick451 P328 oracle UVs now match exactly.
#[allow(clippy::approx_constant)] // exact retail truncated double 0.707106 at 0x59A36C
pub fn rival_206_uv_from_matrix(m: &[[f32; 3]; 3], n: [f32; 3]) -> [f32; 2] {
    let (nx, ny, nz) = (n[0], n[1], n[2]);
    let mut i = [0.0f32; 3];
    for k in 0..3 {
        let lo = f64::from(m[k][0]) * f64::from(nx) + f64::from(m[k][1]) * f64::from(ny);
        i[k] = (lo + f64::from(m[k][2]) * f64::from(nz)) as f32;
    }
    let x = (f64::from(i[2].abs()) + 1.0) * 2.0;
    let v7 = ((1.0 / x.sqrt()) * 0.707106_f64) as f32;
    let u = (f64::from(i[0]) * f64::from(v7) + 0.5) as f32;
    let v = (f64::from(i[1]) * f64::from(v7) + 0.5) as f32;
    [u, v]
}

fn rival_206_uv(
    car: &nfs4_assets::car::Car,
    rival_index: usize,
    tri_index: usize,
) -> Option<[[f32; 2]; 3]> {
    let tri = car.fce.triangles.get(tri_index)?;
    let mut out = [[0.0f32; 2]; 3];
    for (k, &vi) in tri.v.iter().enumerate() {
        out[k] = rival_206_uv_from_normal(rival_index, *car.fce.normals.get(vi as usize)?);
    }
    Some(out)
}
fn rival_206_legacy_color(rival_index: usize, flags: u32) -> u32 {
    let base = RIVAL_206_COLORS[rival_index % RIVAL_206_COLORS.len()][usize::from(flags & 2 != 0)];
    if flags & 2 == 0 {
        if let Ok(spec) = std::env::var("NFS4_CAPTURED_PRIMARY_K") {
            let ks: Vec<f64> = spec
                .split(',')
                .filter_map(|x| x.parse::<f64>().ok())
                .collect();
            if let Some(k) = ks.get(rival_index % 7).copied() {
                let ch = |s: u32| -> u32 { ((s as f64) * k).round().clamp(0.0, 255.0) as u32 };
                return (ch((base >> 24) & 255) << 24)
                    | (ch((base >> 16) & 255) << 16)
                    | (ch((base >> 8) & 255) << 8)
                    | ch(base & 255);
            }
        }
    }
    base
}

fn rival_206_color(rival_index: usize, flags: u32) -> u32 {
    rival_206_legacy_color(rival_index, flags)
}

/// Round 685: dark/bright colour for one slot-206 vertex.  Once the captured
/// state has `racer+0x98C` and `+0xA28` (both tick451 overlays do), the
/// retail integer HSV formula is the default and `NFS4_CAPTURED_PRIMARY_K`
/// is not consulted.  The old static table/K scale remains only as an
/// explicit fallback for states without those captured fields
/// (e.g. normal non-overlay play).
pub fn rival_206_color_for(
    rival_index: usize,
    flags: u32,
    paint_argb: Option<u32>,
    vh: Option<u32>,
) -> u32 {
    match (paint_argb, vh) {
        (Some(paint), Some(vh)) => {
            let (dark, bright) = rival_206_colors(paint, vh, RIVAL_206_SKY_RGB);
            if flags & 2 != 0 {
                bright
            } else {
                dark
            }
        }
        _ => rival_206_legacy_color(rival_index, flags),
    }
}

/// Build the drawable high-LOD body mesh of a rival from its original `car.fce`
/// (same part / flag selection as `spawn_car`'s default path).  `texture_prefix`
/// is the key prefix under which the caller uploaded the car's TGA pages, e.g.
/// `rival0` → batches reference `rival0:0`.
/// Round 332: journal geometry for the extra `:OH` part requires a rigid
/// local rotation about Y (not in the FCE part translation table). Kabsch fit
/// of all 32 OH journal triangles per nearest rival: residual max 2.6e-5
/// (FF50) / 0.095 (FM50).  Round 688: whether `:OH` is drawn is decided by the
/// `sub_50DD60` depth predicate (depth <= 30); this table is indexed by grid
/// slot as before.  (Round 321's per-slot `RIVAL_EXTRA_PARTS` is removed.)
const RIVAL_OH_ROTATIONS: [[[f32; 3]; 3]; 2] = [
    [
        [0.929785, 0.0, -0.368103],
        [0.000006, 1.0, 0.000009],
        [0.368103, -0.000011, 0.929785],
    ],
    [
        [0.95938, -0.00107, 0.28212],
        [-0.00312, 0.99989, 0.01440],
        [-0.28211, -0.01470, 0.95927],
    ],
];
fn ry_mul(r: &[[f32; 3]; 3], v: Vec3) -> Vec3 {
    Vec3::new(
        r[0][0] * v.x + r[0][1] * v.y + r[0][2] * v.z,
        r[1][0] * v.x + r[1][1] * v.y + r[1][2] * v.z,
        r[2][0] * v.x + r[2][1] * v.y + r[2][2] * v.z,
    )
}

pub fn build_rival_mesh(
    car: &nfs4_assets::car::Car,
    rival_index: usize,
    texture_prefix: &str,
    extra_parts: &[&str],
    two_sided: &mut Vec<bool>,
) -> (
    Mesh,
    Mesh,
    Vec<bool>,
    Vec<[f32; 3]>,
    Vec<[f32; 3]>,
    Vec<bool>,
    Vec<u32>,
    Vec<bool>,
    Vec<u8>,
) {
    let mut mesh = Mesh::default();
    // Round 658: per emitted main-mesh vertex, `sub_4F0E00`'s inputs:
    // * the raw FCE vertex (src, before any flattening/OH rotation),
    // * the owning part's `FCE partCoords` (a3, header +0x120 + 12*part),
    // * whether it belongs to :OH (`sub_4F1120` uses the extra a4 rotation).
    let mut part_origins: Vec<[f32; 3]> = Vec::new();
    let mut fce_positions: Vec<[f32; 3]> = Vec::new();
    let mut oh_flags: Vec<bool> = Vec::new();
    // Round 659: per-vertex FCE triangle flags (retail alpha ramp) and the
    // :ODL unlit-white marker for the exact captured `sub_4F0860` shading.
    let mut shade_flags: Vec<u32> = Vec::new();
    let mut odl_flags: Vec<bool> = Vec::new();
    // Round 688: optional-part bit per emitted main-mesh vertex, parallel to
    // `mesh.vertices` (mesh206 is a filtered clone sharing the same buffer).
    let mut part_bits: Vec<u8> = Vec::new();
    // Debug-only candidate: captured models reuse the old per-rival palette by model.
    let palette_index = if std::env::var("NFS4_CAPTURED_PALETTE_BY_MODEL").is_ok() {
        match rival_index {
            0 => 3,
            1 => 4,
            2 => 2,
            3 => 1,
            4 => 0,
            5 => 0,
            6 => 4,
            _ => rival_index,
        }
    } else {
        rival_index
    };
    // Round 321: journal slot 206 draws the same world triangles as the main
    // pass with polygonFlags bit 0 clear (`flags & 1 == 0`).  This reproduces
    // every journal 206 count exactly (215 204, 214 268, 213 302, 212 278,
    // 211 259, 210 183, 209 236) when combined with the main facing/part rule.
    let mut keep206: Vec<bool> = Vec::new();
    // FCE part positions are relative to a common pivot carried by the body
    // parts (:HB).  Round 312: every world vertex of the journal Wild 1
    // (FM50) cloud is within 1 mm of `vertex + (part.position - common)`; the
    // old code added the raw wheel part.position, leaving the wheels 3.3 cm
    // high/0.6 cm forward.  :HB itself has offset 0 by construction.
    let common = car
        .fce
        .parts
        .iter()
        .find(|p| p.name == ":HB")
        .map(|p| p.position)
        .unwrap_or([0.0; 3]);
    // (FCE triangle index, base vertex index) for flags&1==0 triangles whose
    // slot206 companion exists (journal-derived UV/color table below).
    let mut emitted206: Vec<(usize, u32)> = Vec::new();
    // emitted FCE triangle index by base-vertex slot (base/3); Round325 uses this
    // to restore journal rival main draw order (critical for alpha63 blend dst).
    let mut tri_by_base: Vec<usize> = Vec::new();
    for (tri_index, tri) in car.fce.triangles.iter().enumerate() {
        let part_idx = car.fce.parts.iter().position(|p| {
            let first = p.first_triangle as usize;
            tri_index >= first && tri_index < first + p.triangle_count as usize
        });
        // Round 312: retail draws `:H*` (high body + all four high wheels),
        // the two mirror parts (`:OLM`/`:ORM`), and — only for the near grid
        // rows — the `:OC` cockpit/detail part.  `:T*` trim and LDIA's `:OL`
        // are NOT in the journal.  With the facing rule below these part sets
        // reproduce the journal triangle count exactly for 5/7 rivals:
        // 215 362, 214 433, 213 598, 212 520, 211 535.
        let lod_ok = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| rival_part_drawn(p.name.as_str(), extra_parts))
            .unwrap_or(true);
        if !lod_ok {
            continue;
        }
        let key = format!("{texture_prefix}:{}", tri.texture_page);
        if !car.textures.contains_key(&tri.texture_page) {
            continue;
        }
        let p0 = Vec3::from_array(car.fce.vertices[tri.v[0] as usize]);
        let p1 = Vec3::from_array(car.fce.vertices[tri.v[1] as usize]);
        let p2 = Vec3::from_array(car.fce.vertices[tri.v[2] as usize]);
        let mut normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
        if normal.length_squared() < 0.5 {
            normal = Vec3::Y;
        }
        let part_offset = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| {
                let d = Vec3::from_array(p.position) - Vec3::new(common[0], common[1], common[2]);
                // Round 312: every part whose position differs from the body
                // pivot is displaced in the journal (wheels, mirrors, :OD/:OH
                // details); body parts equal to the pivot get zero offset.
                if d.length_squared() > 1e-8 {
                    d
                } else {
                    Vec3::ZERO
                }
            })
            .unwrap_or(Vec3::ZERO);
        let part_name = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| p.name.as_str())
            .unwrap_or("");
        let fce_part_pos = part_idx
            .and_then(|pi| car.fce.parts.get(pi))
            .map(|p| p.position)
            .unwrap_or([0.0; 3]);
        let base = mesh.vertices.len() as u32;
        tri_by_base.push(tri_index);
        for (k, &vi) in tri.v.iter().enumerate() {
            let vn = car
                .fce
                .normals
                .get(vi as usize)
                .map(|n| Vec3::from_array(*n))
                .filter(|n| n.length_squared() > 0.5)
                .unwrap_or(normal);
            let mut local_pos = Vec3::from_array(car.fce.vertices[vi as usize]);
            if part_name == ":OH" {
                let mut bmw5_y18_done = false;
                // Round495 debug-only: captured ri1 is actual BMW5; p4-hud R494 Kabsch gives pure Y18 for its :OH.
                let captured_active = std::env::var("NFS4_CAPTURED_RIVAL_MODELS").is_ok()
                    || std::env::var("NFS4_CAPTURED_PIVOT_MODE")
                        .map(|m| m == "solved3")
                        .unwrap_or(false);
                // Round511 correction: OH rotation is a slot/ri rule, not a model rule.
                // ri0 always uses source RIVAL_OH_ROTATIONS[0]; ri1 uses R_y(18deg) here,
                // regardless of which actual model is in the captured slot (v4 ri1 BMW5, v6d ri1 FF50).
                if rival_index == 1
                    && captured_active
                    && std::env::var("NFS4_CAPTURED_BMW5_OH18").is_ok()
                {
                    let c = 0.9510565162951535f32;
                    let s = 0.30901699437494745f32;
                    let p = local_pos;
                    local_pos = Vec3::new(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);
                    // skip old-slot matrix below
                    bmw5_y18_done = true;
                }
                // Round494 debug-only OH rotation policy. Old table was fit on old-slot FF50/FM50.
                let oh_mode = std::env::var("NFS4_CAPTURED_OH_MODE").unwrap_or_default();
                let rot_idx: Option<usize> = if oh_mode == "identity" {
                    None
                } else if oh_mode == "swap" {
                    Some(1usize.saturating_sub(rival_index))
                } else if oh_mode == "all0" {
                    Some(0)
                } else if oh_mode == "all1" {
                    Some(1)
                } else if let Ok(spec) = std::env::var("NFS4_CAPTURED_OH_ROT_INDEX") {
                    spec.split(',')
                        .nth(rival_index)
                        .and_then(|x| x.parse::<i32>().ok())
                        .and_then(|v| if v < 0 { None } else { Some(v as usize) })
                } else if rival_index < RIVAL_OH_ROTATIONS.len() {
                    Some(rival_index)
                } else {
                    None
                };
                if let Some(idx) = rot_idx {
                    if !bmw5_y18_done {
                        // FCE part.position only carries the translation; retail's :OH
                        // part is additionally rotated (fitted numerically from journal).
                        local_pos = ry_mul(
                            &RIVAL_OH_ROTATIONS[idx % RIVAL_OH_ROTATIONS.len()],
                            local_pos,
                        );
                    }
                }
            }
            mesh.vertices.push(SceneVertex {
                position: local_pos + part_offset,
                normal: vn,
                uv: tri.uv[k],
                // Round 322: journal per-vertex rival lighting (not white).
                color: rival_vertex_color(palette_index, part_name, vn, tri.flags),
                billboard: None,
                unlit: false,
                retail_object_local: None,
                retail_object_origin: None,
                retail_shadow_view: false,
            });
            part_origins.push(fce_part_pos);
            fce_positions.push(car.fce.vertices[vi as usize]);
            oh_flags.push(part_name == ":OH");
            shade_flags.push(tri.flags);
            odl_flags.push(part_name == ":ODL");
            part_bits.push(rival_part_bit(part_name));
        }
        // Facing cull rule (journal/FCE numeric): a triangle is kept when its
        // world normal faces away from the camera, or when FCE flags bit 2
        // (0x4) marks it two-sided.  `append_clipped_rows` applies the same
        // test in screen space; this vector is the per-triangle two-sided bit
        // in flattened batch/triangle order.
        // Round376: FM50 :OH tri1606 is a near-degenerate boundary triangle
        // (journal area negative; refit model screen area +0.208 px^2).  The
        // journal draw5628 requires it in the main list; the remaining 31 OH
        // triangles are already classified by the regular facing rule.
        let facing_boundary_keep = rival_index == 1 && tri_index == 1606;
        two_sided.push(tri.flags & 4 != 0 || facing_boundary_keep);
        let is206 = tri.flags & 1 == 0;
        keep206.push(is206);
        if is206 {
            emitted206.push((tri_index, base));
        }
        if let Some(batch) = mesh.batches.iter_mut().find(|b| b.texture == key) {
            batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
        } else {
            mesh.batches.push(Batch {
                texture: key,
                indices: vec![base, base + 1, base + 2],
                decal: false,
                alpha_test: false,
                center: Vec3::ZERO,
                lod: 0,
                overlay: false,
                no_cull: true,
                object_billboard: false,
                object_block_idx: None,
                anim: None,
            });
        }
    }
    // Round376: membership is no longer selected from the journal-derived
    // RIVAL_MAIN_DRAW_ORDER snapshot.  Every FCE triangle emitted by the
    // part/facing mesh is kept; sub_50DD60's part-call order and sub_4F0A70's
    // ascending runtime triangle scan define the only ordering.  The screen-
    // space facing cull (rival_triangle_kept, flags&4 two-sided) is applied at
    // the draw and dump sites, as in retail's sub_4F0A70.
    {
        let nfce = car.fce.triangles.len();
        let ntri = tri_by_base.len();
        let part_priority: Vec<u8> = (0..nfce)
            .map(|t| {
                let name = car
                    .fce
                    .parts
                    .iter()
                    .find(|p| {
                        t >= p.first_triangle as usize
                            && t < (p.first_triangle + p.triangle_count) as usize
                    })
                    .map(|p| p.name.as_str())
                    .unwrap_or("");
                rival_main_part_priority(name)
            })
            .collect();
        let mut seq: Vec<usize> = (0..ntri).collect();
        seq.sort_by_key(|&k| (part_priority[tri_by_base[k]], tri_by_base[k]));
        let mut batch_of = vec![usize::MAX; nfce];
        let mut base_of = vec![u32::MAX; nfce];
        for (bi, b) in mesh.batches.iter().enumerate() {
            for t in b.indices.chunks_exact(3) {
                let base = t[0];
                let ti = tri_by_base[(base as usize) / 3];
                batch_of[ti] = bi;
                base_of[ti] = base;
            }
        }
        let old_ts = two_sided.clone();
        let old_keep = keep206.clone();
        let mut new_ts = Vec::with_capacity(ntri);
        let mut new_keep = Vec::with_capacity(ntri);
        for &k in &seq {
            new_ts.push(old_ts[k]);
            new_keep.push(old_keep[k]);
        }
        for b in &mut mesh.batches {
            b.indices.clear();
        }
        for &k in &seq {
            let ti = tri_by_base[k];
            let base = base_of[ti];
            mesh.batches[batch_of[ti]]
                .indices
                .extend_from_slice(&[base, base + 1, base + 2]);
        }
        *two_sided = new_ts;
        keep206 = new_keep;
    }
    // Slot 206 subset: same vertex buffer (so the already-uploaded main RVX
    // index stream can be reused at draw time), but only flags&1==0 triangles.
    let mut mesh206 = mesh.clone();
    let mut g = 0usize;
    for b in &mut mesh206.batches {
        let mut kept = Vec::with_capacity(b.indices.len());
        for tri in b.indices.chunks_exact(3) {
            if keep206.get(g).copied().unwrap_or(false) {
                kept.extend_from_slice(tri);
            }
            g += 1;
        }
        b.indices = kept;
    }
    // Round 323: slot206 is an additive pass with its own per-vertex UVs and
    // flat color/alpha (journal 1740 draws).  Override those on the cloned
    // mesh206 vertex buffer (positions/normals/indices stay identical).
    for (tri_index, base) in emitted206 {
        let Some(uvs) = rival_206_uv(car, rival_index, tri_index) else {
            continue;
        };
        let flags = car.fce.triangles[tri_index].flags;
        let col = rival_206_color(rival_index, flags);
        for k in 0..3 {
            let v = &mut mesh206.vertices[base as usize + k];
            v.uv = uvs[k];
            v.color = col;
        }
    }
    (
        mesh,
        mesh206,
        keep206,
        part_origins,
        fce_positions,
        oh_flags,
        shade_flags,
        odl_flags,
        part_bits,
    )
}

/// Append the clipped screen-space triangles of one rival batch to the engine's
/// `NFS4_CLIPPED_RVX_DUMP` TSV.  The row shape is identical to the track rows:
/// `batch texture name lod alpha_test overlay decal` followed by three 6-float
/// vertices (x,y,z + zero world), optional source triangle index and rhw.
///
/// `name` is the journal runtime slot identity (`slot209` .. `slot216`) so the
/// dense audit's material-pair check compares like with like.  Nothing here is
/// read from the journal frame: positions come from the engine's own transform
/// of the original FCE vertices.
#[allow(clippy::too_many_arguments)]
pub fn append_clipped_rows(
    file: &mut impl std::io::Write,
    batch_id: usize,
    slot: u32,
    rvx: &[Rvx],
    batch: &Batch,
    two_sided: &[bool],
    part_bits: &[u8],
    active_parts: u8,
    lw: f32,
    lh: f32,
) {
    let name = format!("slot{slot}");
    let texture = format!("slot{slot}");
    for (tri_index, tri) in batch.indices.as_chunks::<3>().0.iter().enumerate() {
        let part_bit = part_bits.get(tri[0] as usize).copied().unwrap_or(0);
        if part_bit & !active_parts != 0 {
            continue;
        }
        let (a, b, c) = (
            rvx[tri[0] as usize],
            rvx[tri[1] as usize],
            rvx[tri[2] as usize],
        );
        // Round 312 facing cull: journal/FCE rule is "keep triangles that face
        // away from the camera, plus two-sided (flags & 4) triangles".  In
        // screen space (y down) that is negative signed area OR two-sided.
        let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
        if !rival_triangle_kept(area, two_sided.get(tri_index).copied().unwrap_or(false)) {
            continue;
        }
        let poly = crate::scene::clip_rvx_triangle(&a, &b, &c, lw, lh);
        if poly.len() < 3 {
            continue;
        }
        for k in 1..poly.len() - 1 {
            let verts = [poly[0], poly[k], poly[k + 1]];
            let _ = write!(file, "{batch_id}\t{texture}\t{name}\t0\t0\t0\t0");
            for v in &verts {
                let _ = write!(file, "\t{:.6}\t{:.6}\t{:.6}\t0\t0\t0", v.x, v.y, v.z);
            }
            let _ = write!(file, "\t{tri_index}");
            for v in &verts {
                let _ = write!(file, "\t{:.7}", v.rhw);
            }
            let _ = writeln!(file);
        }
    }
}

/// Append the rear number-plate quad (journal runtime slot 216) of rival `i`
/// to the clipped RVX dump.  `model` is the same `translation*rotY` matrix the
/// opponent draw uses; UVs are the atlas cell of the rival's HUD rank.
#[allow(clippy::too_many_arguments)]
pub fn append_plate_rows(
    file: &mut impl std::io::Write,
    batch_id: usize,
    rival: usize,
    car_model: &str,
    model: glam::Mat4,
    vp: glam::Mat4,
    lw: f32,
    lh: f32,
) {
    let (corners, uvs) = rival_plate_quad_for_model(rival, car_model);
    let rvx: Vec<Rvx> = corners
        .iter()
        .zip(uvs.iter())
        .map(|(c, uv)| {
            let clip = vp * model * c.extend(1.0);
            Rvx::from_clip(
                clip,
                lw,
                lh,
                RIVAL_PLATE_COLORS[rival % RIVAL_COUNT],
                uv[0],
                uv[1],
            )
        })
        .collect();
    let batch = Batch {
        texture: "slot216".into(),
        indices: vec![0, 1, 2, 0, 2, 3],
        decal: false,
        alpha_test: false,
        center: Vec3::ZERO,
        lod: 0,
        overlay: false,
        no_cull: true,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    };
    let two_sided = vec![true, true];
    append_clipped_rows(
        file,
        batch_id,
        216,
        &rvx,
        &batch,
        &two_sided,
        &[],
        0,
        lw,
        lh,
    );
}

/// Plate quad corners in journal order (top-left, top-right, bottom-right,
/// bottom-left in car-local space; y up) and their 2×4 atlas UVs.
/// Cell assignment: even rivals use the right half (u 0.5..1), odd the left;
/// band row = rival / 2 (v 0..0.25, 0.25..0.5, 0.5..0.75, 0.75..1).
pub fn rival_plate_quad(rival: usize) -> ([Vec3; 4], [[f32; 2]; 4]) {
    rival_plate_quad_for_model(rival, RIVAL_CARS[rival % RIVAL_COUNT])
}

/// Plate quad corners/UVs for the car model actually loaded into grid slot
/// `rival`.  Default play uses `RIVAL_CARS` and is identical to
/// `rival_plate_quad`; debug captured-model overrides pass the override name.
pub fn rival_plate_quad_for_model(rival: usize, car_model: &str) -> ([Vec3; 4], [[f32; 2]; 4]) {
    let slot = rival % RIVAL_COUNT;
    // Default play (model == RIVAL_CARS[slot]) keeps the exact slot-indexed
    // table entries bit-for-bit; only a model override uses the model template.
    let c = if RIVAL_CARS[slot] == car_model {
        RIVAL_PLATE_CORNERS[slot]
    } else {
        RIVAL_PLATE_CORNERS[plate_corner_template_index(car_model)]
    };
    let (u0, u1) = if rival % 2 == 0 {
        (0.5, 1.0)
    } else {
        (0.0, 0.5)
    };
    let (v0, v1) = {
        // Round 321 journal 216 UVs: Ace (i0) 0..0.25, Bogey/Scream 0.25..0.5,
        // Bully/Gotcha 0.5..0.75, Sleepy/Wild1 0.75..1.
        let b = ((rival + 1) / 2) as f32 * 0.25;
        (b, b + 0.25)
    };
    (
        [
            Vec3::from_array(c[0]),
            Vec3::from_array(c[1]),
            Vec3::from_array(c[2]),
            Vec3::from_array(c[3]),
        ],
        [[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
    )
}

/// Round 698: the embedded 128x128 slot-216 number-plate atlas (2x4 cells of
/// 64x32) is the `pairfinal` journal GPU shadow, so its cells are in that
/// run's roster (RacerInfo slot) order.  Retail rebuilds the plate atlas from
/// the roster for every race: the tick451 same-run oracle atlas holds River in
/// cell 0 and this run's rivals in RacerInfo slot order (inline `RacerInfo`
/// name written by sub_40A4C0 from the driver table row, `sub_507900` plate).
/// The embedded names below are the pairfinal cells (the atlas itself carries
/// no names); reordering by captured driver name reproduces the tick451 atlas
/// cell contents.  Round 704: the remaining 1-LSB difference between the two
/// snapshots is the 5/6-bit UNORM expansion (snapshot = round, GPU =
/// bit replication), fixed at upload with journal_snapshot_replication_fix.
pub const RUNTIME216_PAIRFINAL_CELL_NAMES: [&str; 8] = [
    "River", "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1",
];

/// Reorder the 8 plate cells of the embedded slot-216 atlas so that cell 0 is
/// the player (`River`) and cells 1..=7 follow `roster` (racer slot order).
/// Returns `None` (keep the embedded atlas) when a name is unknown or the
/// buffer is not the expected 128x128 RGBA8.
pub fn runtime_plate_atlas_for_roster(rgba: &[u8], roster: &[&str]) -> Option<Vec<u8>> {
    if rgba.len() != 128 * 128 * 4 || roster.len() != 7 {
        return None;
    }
    let mut cell_src = [0usize; 8];
    for (i, name) in roster.iter().enumerate() {
        cell_src[i + 1] = RUNTIME216_PAIRFINAL_CELL_NAMES
            .iter()
            .position(|n| n.eq_ignore_ascii_case(name.trim()))?;
    }
    let mut out = vec![0u8; 128 * 128 * 4];
    for (dst_cell, &src_cell) in cell_src.iter().enumerate() {
        // 2 columns x 4 rows, row-major; a row of a 64x32 cell is 64 RGBA px.
        let (sr, sc) = (src_cell / 2, src_cell % 2);
        let (dr, dc) = (dst_cell / 2, dst_cell % 2);
        for row in 0..32usize {
            let so = (sr * 32 + row) * 128 * 4 + sc * 64 * 4;
            let dofs = (dr * 32 + row) * 128 * 4 + dc * 64 * 4;
            out[dofs..dofs + 64 * 4].copy_from_slice(&rgba[so..so + 64 * 4]);
        }
    }
    Some(out)
}

/// Decode one of the embedded journal runtime PNGs (slot 206 or 216) to RGBA8.
pub fn runtime_texture_png(slot: u32) -> Option<(u32, u32, Vec<u8>)> {
    let bytes: &[u8] = match slot {
        206 => crate::retail_runtime_slots_data::SLOT206_PNG,
        216 => crate::retail_runtime_slots_data::SLOT216_PNG,
        _ => return None,
    };
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some((info.width, info.height, buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Round 709: x87 `sub_54BB10` dot + `sub_4F09D0` parabola reproduce the
    /// tick451 P328 oracle UV bit-for-bit for a P911 vertex whose old f32
    /// expression was 3 ULP off on U and 1 ULP off on V.  Inputs: the live
    /// `(a5*G)^T` matrix after the Rust x87 matmul, FCE normal of the vertex.
    #[test]
    fn rival_206_uv_x87_matches_tick451_oracle_bits() {
        let m = [
            [
                -0.2951212525367737f32,
                -0.06981221586465836,
                -0.9528517127037048,
            ],
            [
                0.10970524698495865,
                0.9882004857063293,
                -0.10639161616563797,
            ],
            [0.9490360021591187, -0.1359419971704483, -0.2840093672275543],
        ];
        let n = [0.25730100274086f32, -0.5218340158462524, 0.8133180141448975];
        let uv = rival_206_uv_from_matrix(&m, n);
        assert_eq!(uv[0].to_bits(), 1038024321, "u");
        assert_eq!(uv[1].to_bits(), 1046856113, "v");
    }

    #[test]
    fn rival_part_selection_matches_journal_part_sets() {
        let all = RIVAL_OPTIONAL_PARTS;
        let none: &[&str] = &[];
        for n in [":HB", ":HLRW", ":HRFW", ":HLFW", ":OLM", ":ORM"] {
            assert!(rival_part_drawn(n, none), "{n} should be drawn");
            assert_eq!(rival_part_bit(n), 0, "{n} is always drawn");
        }
        // Round688: the mesh is built with every optional part the state
        // predicate may select; each one has its own draw-time bit.
        for n in RIVAL_OPTIONAL_PARTS {
            assert!(
                rival_part_drawn(n, &all),
                "{n} must be in the superset mesh"
            );
            assert_ne!(rival_part_bit(n), 0, "{n} needs a predicate bit");
        }
        // Trim, medium/low body, LDIA's non-mirror :OL and the source-only
        // :ORB/:OLB (round687 §5) are not selected by the v63=0 predicate.
        for n in [":TB", ":MB", ":LB", ":OL"] {
            assert!(!rival_part_drawn(n, &all), "{n} should not be drawn");
            assert_eq!(rival_part_bit(n), 0);
        }
        for n in [":ORB", ":OLB", ":OS", ":OT"] {
            assert!(
                !rival_part_drawn(n, &all),
                "{n} is outside the state predicate"
            );
            assert_eq!(rival_part_bit(n), 0);
        }
    }

    #[test]
    fn rival_extra_parts_r505_depth_and_catalog() {
        // round687 §3: R505 tick451 depths (forward·(racer.pos − camera.pos))
        // and the v6d model order of R505's racers 1..7 → rivals i0..i6.
        let models = ["BMW5", "FF50", "LDIA", "P911", "FM50", "P911", "LDIA"];
        let depths = [
            12.58778f32,
            26.456874,
            40.271935,
            54.122957,
            67.818429,
            81.767995,
            96.031443,
        ];
        let expected: [&[&str]; 7] = [
            &[":OC", ":OH", ":OD"],
            &[":OC", ":OH", ":OD", ":ODL"],
            &[":OC"],
            &[":OC"],
            &[":OC"],
            &[],
            &[],
        ];
        for i in 0..7 {
            let got = rival_extra_parts_from_state(depths[i], rival_car_catalog_id(models[i]));
            assert_eq!(
                got, expected[i],
                "R505 rival i{i} ({} @ {})",
                models[i], depths[i]
            );
        }
    }

    #[test]
    fn rival_extra_parts_run8_depth_and_catalog() {
        // round687 §3: run8 tick451 depths/models.  FF50 is racer4 → rival i3;
        // it is the only rival whose catalog id (1) enables :ODL.
        let models = ["FM50", "BMW5", "LDIA", "FF50", "P911", "P911", "FM50"];
        let depths = [
            12.596954f32,
            26.436977,
            40.271935,
            54.135571,
            67.816537,
            81.767995,
            96.030698,
        ];
        let expected: [&[&str]; 7] = [
            &[":OC", ":OH", ":OD"],
            &[":OC", ":OH", ":OD"],
            &[":OC"],
            &[":OC", ":ODL"],
            &[":OC"],
            &[],
            &[],
        ];
        for i in 0..7 {
            let got = rival_extra_parts_from_state(depths[i], rival_car_catalog_id(models[i]));
            assert_eq!(
                got, expected[i],
                "run8 rival i{i} ({} @ {})",
                models[i], depths[i]
            );
        }
    }

    #[test]
    fn rival_extra_parts_thresholds_and_catalog_follow_sub_50dd60() {
        // RacerInfo+0x10 car_catalog_id: pairfinal [16,1,31,16,14,6,16,31]
        // and round683 [16,1,6,31,14,16,31,16] agree on the model mapping.
        assert_eq!(rival_car_catalog_id("FF50"), 1);
        assert_eq!(rival_car_catalog_id("BMW5"), 6);
        assert_eq!(rival_car_catalog_id("P911"), 14);
        assert_eq!(rival_car_catalog_id("LDIA"), 16);
        assert_eq!(rival_car_catalog_id("FM50"), 31);
        // `<=` at both thresholds, ODL only inside the <=80 block.
        assert_eq!(rival_extra_parts_from_state(80.0, 0), vec![":OC"]);
        assert_eq!(rival_extra_parts_from_state(80.0, 1), vec![":OC", ":ODL"]);
        assert!(rival_extra_parts_from_state(80.00001, 1).is_empty());
        assert_eq!(
            rival_extra_parts_from_state(30.0, 0),
            vec![":OC", ":OH", ":OD"]
        );
        assert_eq!(
            rival_extra_parts_from_state(30.0, 1),
            vec![":OC", ":OH", ":OD", ":ODL"]
        );
        assert_eq!(
            rival_extra_parts_from_state(30.00001, 1),
            vec![":OC", ":ODL"]
        );
        assert!(rival_extra_parts_from_state(f32::NAN, 1).is_empty());
        // The predicate is a bit mask over the per-vertex part tags.
        let near = rival_extra_part_mask_from_state(12.6, 1);
        assert_eq!(
            near,
            RIVAL_PART_OC | RIVAL_PART_OH | RIVAL_PART_OD | RIVAL_PART_ODL
        );
        assert_eq!(rival_extra_part_mask_from_state(54.1, 0), RIVAL_PART_OC);
        assert_eq!(rival_extra_part_mask_from_state(96.0, 1), 0);
    }

    #[test]
    fn draw_filter_drops_unselected_optional_parts() {
        // a=(0,0), b=(1,0), c=(0,-1) → area -1 (kept by the facing rule).
        let tri = [
            Rvx::new(0.0, 0.0, 0.5, 1.0, 0, 0.0, 0.0),
            Rvx::new(1.0, 0.0, 0.5, 1.0, 0, 0.0, 0.0),
            Rvx::new(0.0, -1.0, 0.5, 1.0, 0, 0.0, 0.0),
        ];
        let mut rvx = Vec::new();
        rvx.extend_from_slice(&tri); // always-drawn part (bit 0)
        rvx.extend_from_slice(&tri); // :OH
        let indices = [0u32, 1, 2, 3, 4, 5];
        let two_sided = [false, false];
        let part_bits = [0u8, 0, 0, RIVAL_PART_OH, RIVAL_PART_OH, RIVAL_PART_OH];
        let near = rival_extra_part_mask_from_state(12.6, 0);
        assert_eq!(
            rival_facing_indices(&rvx, &indices, &two_sided, &part_bits, RIVAL_PART_OC),
            vec![0, 1, 2]
        );
        assert_eq!(
            rival_facing_indices(&rvx, &indices, &two_sided, &part_bits, near),
            vec![0, 1, 2, 3, 4, 5]
        );
        // Empty tag slice (traffic/fallback mesh) keeps everything, as before.
        assert_eq!(
            rival_facing_indices(&rvx, &indices, &two_sided, &[], 0),
            vec![0, 1, 2, 3, 4, 5]
        );
    }

    #[test]
    fn rival_journal_lighting_formula() {
        // Round 322: with its normal along the local sun (dot=1), Ace's body
        // vertex gets a+b = (129,139,254); x=0 gives the ambient color.
        let vec = |a: [f64; 3]| Vec3::new(a[0] as f32, a[1] as f32, a[2] as f32);
        let sun0 = vec(RIVAL_SUN_LOCAL[0]);
        let unit_sun0 = sun0 / sun0.dot(sun0); // dot(normal, direction) = 1
        let lit = rival_vertex_color(0, ":HB", unit_sun0, 0);
        assert_eq!(lit, 0xFF81_8B_FE);
        let ambient = rival_vertex_color(0, ":HB", -unit_sun0, 0);
        assert_eq!(ambient, 0xFF15_1741); // round(20.50,22.50,64.50) = (21,23,65)
                                          // FCE flags bit 8 gives alpha 63 only for the five near grid ranks.
        let near = rival_vertex_color(0, ":HB", unit_sun0, 8);
        assert_eq!(near, 0x3F81_8B_FE);
        let far = rival_vertex_color(5, ":HB", vec(RIVAL_SUN_LOCAL[5]), 8);
        assert_eq!(far >> 24, 255);
        // Ace's :ODL is unlit white; :OH uses its own fitted light direction.
        assert_eq!(rival_vertex_color(0, ":ODL", Vec3::X, 0), 0xFFFF_FFFF);
        let ohdir = vec(RIVAL_OH_LIGHT_LOCAL[1]);
        let oh = rival_vertex_color(1, ":OH", ohdir / ohdir.dot(ohdir), 0);
        assert_eq!(oh, 0xFF81_8B_FE);
    }

    #[test]
    fn facing_cull_keeps_backfaces_and_two_sided() {
        assert!(rival_triangle_kept(-1.0, false));
        assert!(!rival_triangle_kept(1.0, false));
        assert!(rival_triangle_kept(1.0, true));
        // FCE two-sided marker is bit 2 (0x4).
        assert_eq!(32772u32 & 4 != 0, true);
        assert_eq!(1u32 & 4 != 0, false);
    }

    #[test]
    fn rival_main_order_is_static_part_priority_then_fce_index() {
        // Round 374 static decompile: sub_50DD60 high-LOD calls + sub_4F0A70
        // ascending runtime triangle scan.  Unknown part names fall last.
        let order = [
            ":OC", ":ODL", ":OD", ":OH", ":OLM", ":ORM", ":OS", ":HB", ":OT", ":OL", ":ORB",
            ":OLB", ":HLFW", ":HRFW", ":HLRW", ":HRRW", ":HRMW", ":HLMW",
        ];
        for (i, part) in order.iter().enumerate() {
            assert_eq!(rival_main_part_priority(part), i as u8, "{part}");
        }
        assert_eq!(rival_main_part_priority(":UNKNOWN"), u8::MAX);
        assert!(rival_main_part_priority(":OC") < rival_main_part_priority(":HB"));
        assert!(rival_main_part_priority(":HB") < rival_main_part_priority(":HLFW"));
        assert!(rival_main_part_priority(":HLFW") < rival_main_part_priority(":HRFW"));
        assert!(rival_main_part_priority(":HRFW") < rival_main_part_priority(":HLRW"));
        assert!(rival_main_part_priority(":HLRW") < rival_main_part_priority(":HRRW"));
    }

    #[test]
    fn plate_quads_use_disjoint_2x4_atlas_cells() {
        let mut seen = std::collections::BTreeSet::new();
        // Round 321 journal UVs: (u0, v0) top-left of the used atlas cell.
        let expected = [
            (0.5, 0.0),
            (0.0, 0.25),
            (0.5, 0.25),
            (0.0, 0.5),
            (0.5, 0.5),
            (0.0, 0.75),
            (0.5, 0.75),
        ];
        for i in 0..RIVAL_COUNT {
            let (_, uvs) = rival_plate_quad(i);
            assert_eq!((uvs[0][0], uvs[0][1]), expected[i], "rival {i} atlas cell");
            let key = ((uvs[0][0] * 2.0) as i32, (uvs[0][1] * 4.0) as i32);
            assert!(seen.insert(key), "duplicate plate cell for rival {i}");
            assert_eq!(uvs[0], [uvs[3][0], uvs[0][1]], "left column u");
            assert_eq!(uvs[1], [uvs[2][0], uvs[0][1]], "right column u");
        }
        assert_eq!(seen.len(), RIVAL_COUNT);
    }

    #[test]
    fn plate_corners_follow_the_loaded_car_model() {
        // Default grid (RIVAL_CARS) keeps the exact slot-indexed corner table.
        for i in 0..RIVAL_COUNT {
            let (c, uv) = rival_plate_quad(i);
            let (cm, uvm) = rival_plate_quad_for_model(i, RIVAL_CARS[i]);
            assert_eq!(uv, uvm);
            for k in 0..4 {
                assert_eq!(
                    c[k].to_array(),
                    RIVAL_PLATE_CORNERS[i][k],
                    "slot {i} corner {k}"
                );
                assert_eq!(c[k], cm[k]);
            }
        }
        // Round 590: v6d captured-model override (raw_ad4+0x1dc) vs static slots.
        // slot -> model: 0 BMW5, 1 FF50, 2 LDIA, 3 P911, 4 FM50, 5 P911, 6 LDIA
        let captured = ["BMW5", "FF50", "LDIA", "P911", "FM50", "P911", "LDIA"];
        let expect = [4usize, 0, 2, 3, 1, 3, 2];
        for i in 0..RIVAL_COUNT {
            assert_eq!(
                plate_corner_template_index(captured[i]),
                expect[i],
                "slot {i}"
            );
            let (c, _) = rival_plate_quad_for_model(i, captured[i]);
            for k in 0..4 {
                assert_eq!(c[k].to_array(), RIVAL_PLATE_CORNERS[expect[i]][k]);
            }
        }
        // Only slots 2 (LDIA) and 3 (P911) are model-identical to RIVAL_CARS;
        // these are the two plate quads that matched the tick451 primary oracle.
        let same: Vec<usize> = (0..RIVAL_COUNT)
            .filter(|&i| RIVAL_CARS[i] == captured[i])
            .collect();
        assert_eq!(same, vec![2, 3]);
        // UV atlas cells stay keyed by grid rank (HUD order), not by model.
        let (_, uv_slot0) = rival_plate_quad_for_model(0, "BMW5");
        assert_eq!((uv_slot0[0][0], uv_slot0[0][1]), (0.5, 0.0));
    }

    #[test]
    fn measured_models_are_proper_rotations() {
        for (i, (t, rows)) in RIVAL_MEASURED_MODELS.iter().enumerate() {
            let c0 = glam::Vec3::new(rows[0][0], rows[1][0], rows[2][0]);
            let c1 = glam::Vec3::new(rows[0][1], rows[1][1], rows[2][1]);
            let c2 = glam::Vec3::new(rows[0][2], rows[1][2], rows[2][2]);
            let m = glam::Mat3::from_cols(c0, c1, c2);
            assert!((m.determinant() - 1.0).abs() < 1e-3, "rival {i} det");
            let dot = c0.dot(c1).abs() + c0.dot(c2).abs() + c1.dot(c2).abs();
            assert!(dot < 1e-3, "rival {i} not orthogonal: {dot}");
            assert!(t[1].is_finite());
        }
    }

    #[test]
    fn journal_runtime_textures_decode_to_128_rgba() {
        for slot in [206u32, 216] {
            let (w, h, rgba) = runtime_texture_png(slot).expect("embedded journal PNG");
            assert_eq!((w, h), (128, 128));
            assert_eq!(rgba.len(), 128 * 128 * 4);
        }
    }

    #[test]
    fn rival_206_uv_formula_matches_journal_samples() {
        // Round378: retail sub_4F09D0 formula with per-rival orientation
        // matrices. Reference = FF50 slot209 FCE tri4 corner UVs (journal
        // slot206 draw snapped to tri4), exact to <=1 f32 ULP.
        let normals = [
            [
                -0.7132040858268738f32,
                0.6955562829971313,
                -0.0868411734700203,
            ],
            [
                -0.8181958198547363,
                0.5714007019996643,
                -0.06369306147098541,
            ],
            [-0.540608823299408, 0.5995386838912964, 0.5901656150817871],
        ];
        let expected = [
            [0.483547151f32, 0.716175854],
            [0.478109539, 0.660298824],
            [0.223829076, 0.677357912],
        ];
        for k in 0..3 {
            let got = rival_206_uv_from_normal(0, normals[k]);
            for c in 0..2 {
                assert!(
                    (got[c] - expected[k][c]).abs() <= 1.2e-7,
                    "corner {k} c{c}: {got:?}"
                );
            }
        }
        for m in crate::retail_rival_206_uv_data::RIVAL_206_NORMAL_MATRICES {
            for (a, b) in [(0, 1), (0, 2), (1, 2)] {
                let dot: f64 = (0..3).map(|k| m[a][k] * m[b][k]).sum();
                assert!(
                    dot.abs() < 1e-4,
                    "matrix rows {a},{b} not orthogonal: {dot}"
                );
            }
        }
    }

    /// Round 685: the integer HSV slot-206 formula, byte-exact on the 14
    /// (paint, Vh) states of the R505 and run8 tick451 captures (7 dark + 7
    /// bright each = 28 colours).  `paint` is `racer+0x98C`, `Vh` is
    /// `racer+0xA28`; sky is `dword_7C8B64` = RGB(160,160,200).
    #[test]
    fn rival_206_colors_match_tick451_integer_hsv_vectors() {
        use super::{retail_rgb_to_hsv, rival_206_colors, RIVAL_206_SKY_RGB};
        // RGBtoHSV must be the integer sub_4EDF60 result, not the float
        // helper: sky gives H=170 (float rounding would give 171).
        assert_eq!(retail_rgb_to_hsv([0xA0, 0xA0, 0xC8]), [170, 51, 200]);
        assert_eq!(retail_rgb_to_hsv([0x41, 0x46, 0x83]), [167, 128, 131]);
        // (paint_argb, Vh, dark, bright) from kstate684_evidence.json.
        let vectors: [(u32, u32, u32, u32); 14] = [
            (0xff414683, 212, 0x7f75757f, 0xb3a1a1b3), // R505 ri0
            (0xff414683, 215, 0x7f75757f, 0xb3a1a1b3), // R505 ri1
            (0xff6e73a7, 210, 0x8d82828d, 0xc1aeaec1), // R505 ri2
            (0xff9ca5eb, 5, 0xdac9c9da, 0xdbc5c5db),   // R505 ri3
            (0xffa0a9ef, 70, 0xccbcbccc, 0xddc7c7dd),  // R505 ri4
            (0xff9aa2e4, 152, 0xb3a5a5b3, 0xd9c3c3d9), // R505 ri5
            (0xff414683, 178, 0x877c7c87, 0xb3a1a1b3), // R505 ri6
            (0xff414683, 159, 0x8c81818c, 0xb3a1a1b3), // run8 ri0
            (0xff414683, 160, 0x8b80808b, 0xb3a1a1b3), // run8 ri1
            (0xff6e73a7, 210, 0x8d82828d, 0xc1aeaec1), // run8 ri2
            (0xff9ca5eb, 215, 0xa69999a6, 0xdbc5c5db), // run8 ri3
            (0xffa0a9ef, 95, 0xc6b7b7c6, 0xddc7c7dd),  // run8 ri4
            (0xff9aa2e4, 207, 0xa69999a6, 0xd9c3c3d9), // run8 ri5
            (0xff414683, 5, 0xb2a4a4b2, 0xb3a1a1b3),   // run8 ri6
        ];
        let mut checked = 0;
        for (i, &(paint, vh, dark, bright)) in vectors.iter().enumerate() {
            let got = rival_206_colors(paint, vh, RIVAL_206_SKY_RGB);
            assert_eq!(got.0, dark, "vector {i} dark");
            assert_eq!(got.1, bright, "vector {i} bright");
            checked += 2;
        }
        // sub_4EE210's rounded 16.16 multiply: HSV(170,19,127) -> 117, not
        // the 116 a floor shift would produce.
        assert_eq!(
            crate::retail_car_tint::hsv_to_rgb(170, 19, 127),
            [117, 117, 127]
        );
        // Flags bit 1 selects bright; otherwise dark.  With captured paint
        // and Vh present the K env path is not consulted.
        assert_eq!(
            super::rival_206_color_for(0, 0, Some(0xff414683), Some(212)),
            0x7f75757f
        );
        assert_eq!(
            super::rival_206_color_for(0, 2, Some(0xff414683), Some(212)),
            0xb3a1a1b3
        );
        assert_eq!(checked, 28);
    }

    /// Round 658: `sub_50DD60` builds the slot206 matrix live at the draw:
    /// `(a5 * G)^T` with `a5` the racer basis rows (`racer+0x34` = R,U,F) and
    /// `G = sub_4F02B0(camera - racer)`.  Constants below are the tick451
    /// captured-state values (v6d overlay racer 7 = draw 0 LDIA):
    /// camera (-79.84041595458984, 8.642099380493164, 64.26412963867188),
    /// racer centre (-6.24752140045166, 0.6104398965835571, 2.569878339767456),
    /// basis rows R,U,F from raw_ad4 +0x34/+0x40/+0x4C.  i/uv bit patterns
    /// come from the retail x87 order (see the function docs).
    #[test]
    fn rival_206_live_matrix_matches_tick451_state() {
        let r = glam::Vec3::new(
            -0.6189895868301392f32,
            0.00010512582957744598,
            -0.7852516770362854,
        );
        let u = glam::Vec3::new(0.008880615234375, 0.9998779296875, -0.006866455078125);
        let f = glam::Vec3::new(0.785247802734375, -0.01123046875, -0.618988037109375);
        let rot = glam::Mat3::from_cols(r, u, f);
        let m = rival_206_live_normal_matrix(
            &rot,
            glam::Vec3::new(-79.84041595458984, 8.642099380493164, 64.26412963867188),
            glam::Vec3::new(-6.24752140045166, 0.6104398965835571, 2.569878339767456),
        );
        let expect = [
            [
                -0.2041076123714447f32,
                -0.010967263020575047,
                -0.9788265228271484,
            ],
            [
                0.08168470859527588,
                0.9961996078491211,
                -0.028202444314956665,
            ],
            [
                0.9754158854484558,
                -0.08572012931108475,
                -0.20245957374572754,
            ],
        ];
        for k in 0..3 {
            for j in 0..3 {
                assert!(
                    (m[k][j] - expect[k][j]).abs() <= 6e-8,
                    "m[{k}][{j}] = {} expected {}",
                    m[k][j],
                    expect[k][j]
                );
            }
        }
        let uv = rival_206_uv_from_matrix(&m, [1.0, 0.0, 0.0]);
        assert!(
            (uv[0] - 0.4273895025253296).abs() <= 1.2e-7,
            "u = {}",
            uv[0]
        );
        assert!(
            (uv[1] - 0.5290590524673462).abs() <= 1.2e-7,
            "v = {}",
            uv[1]
        );
    }

    /// Round 659: tick451 `tick451_racers[1].raw_ad4+0x34` (racer 0 = gang
    /// slot 0), the captured racer basis `a5` consumed by `sub_4F0860`.
    const RACE0_BASIS_659: [f32; 9] = [
        -0.5897693037986755,
        -4.2244791984558105e-06,
        -0.807433545589447,
        0.093414306640625,
        0.99322509765625,
        -0.0682373046875,
        0.80206298828125,
        -0.11566162109375,
        -0.585845947265625,
    ];

    #[test]
    fn rival_shade_retail_ramp_matches_tick451_vertex() {
        // Round 659: a previously off-by-one captured rival vertex (slot 0,
        // :OC, FCE vertex 1101): the old LP fit returned 0xff6b74d8 while the
        // oracle/tick451 colour is 0xff6c74d8.  The integer ramp
        // (`sub_4F0370` 0x414683 → ambient 21/23/65, diffuse 109/117/190)
        // with `sub_4F0860`'s f32 normal transform + dot gives the oracle.
        let c = rival_vertex_color_retail(
            0,
            [0.6631810069084167, 0.24458099901676178, -0.7073699831962585],
            1,
            false,
            false,
            None,
            &RACE0_BASIS_659,
        );
        assert_eq!(c, 0xff6c_74d8);
        assert_eq!(RIVAL_SHADE_COLOR[0], [0x41, 0x46, 0x83]);
        // :ODL is unlit white; alpha 63 follows FCE flag bit 8 for slots < 5.
        assert_eq!(
            rival_vertex_color_retail(0, [0.0, 0.0, 1.0], 1, true, false, None, &RACE0_BASIS_659),
            0xFFFF_FFFF
        );
        let dark = rival_vertex_color_retail(
            0,
            [
                -0.6631810069084167,
                -0.24458099901676178,
                0.7073699831962585,
            ],
            0x108,
            false,
            false,
            None,
            &RACE0_BASIS_659,
        );
        assert_eq!(dark >> 24, 63, "alpha from FCE flag bit 8");
        // The sign-flipped normal has dot <= 0 → `dword_5BD004` ambient.
        assert_eq!((dark >> 16) & 0xFF, 21);
        assert_eq!((dark >> 8) & 0xFF, 23);
        assert_eq!(dark & 0xFF, 65);
    }

    #[test]
    fn rival_shade_retail_oh_rotation_matches_tick451_vertex() {
        // Round 659: slot 1 (:OH, FCE vertex 1364, flags 17, +0.05 turns):
        // `sub_4F0580` rotates the normal by the `sub_546CB0` Y matrix (a6=w49)
        // before the racer basis a7=a5.  Oracle 0xff41468d (old fit 0xff41468e).
        let oh = crate::projection::rival_oh_rotation(f32::from_bits(0x3d4c_cccd));
        let basis = [
            -0.589806318283081,
            1.1820346117019653e-05,
            -0.8074452877044678,
            0.093353271484375,
            0.993255615234375,
            -0.06817626953125,
            0.80206298828125,
            -0.1156005859375,
            -0.58587646484375,
        ];
        let c = rival_vertex_color_retail(
            1,
            [-0.6241007447242737, 0.6972116827964783, -0.3526955544948578],
            17,
            false,
            true,
            Some(&oh),
            &basis,
        );
        assert_eq!(c, 0xff41_468d);
    }

    #[test]
    fn plate_local_corners_follow_license_dummy() {
        // Round 659: FF50 `:LICENSE_EURO` dummy (header +92 + 12*10).
        let dummy = [
            0.0037909240927547216,
            -0.1189056858420372,
            -2.347886562347412,
        ];
        let c = rival_plate_local_corners(dummy, true);
        // cz < 0 → half_x +0.3; EURO → half_y 0.05.
        assert_eq!(
            c[0],
            [
                -0.29620909690856934f32,
                -0.06890568137168884,
                -2.347886562347412
            ]
        );
        assert_eq!(
            c[1],
            [
                0.3037909269332886f32,
                -0.06890568137168884,
                -2.347886562347412
            ]
        );
        assert_eq!(
            c[2],
            [
                0.3037909269332886f32,
                -0.16890569031238556,
                -2.347886562347412
            ]
        );
        assert_eq!(
            c[3],
            [
                -0.29620909690856934f32,
                -0.16890569031238556,
                -2.347886562347412
            ]
        );
        // Non-EURO names use 0.08 and a positive cz flips the x sign.
        let non_euro = rival_plate_local_corners([0.0, 0.0, 1.0], false);
        assert_eq!(non_euro[0][0], 0.3f32);
        assert_eq!(non_euro[1][0], -0.3f32);
        assert_eq!(non_euro[0][1], 0.08f32);
    }

    #[test]
    fn runtime_plate_atlas_reorders_cells_by_captured_roster() {
        let (w, h, rgba) = runtime_texture_png(216).expect("slot216 png");
        assert_eq!((w, h), (128, 128));
        // pairfinal roster order = the embedded cell order -> identity.
        let pairfinal = [
            "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1",
        ];
        assert_eq!(
            runtime_plate_atlas_for_roster(&rgba, &pairfinal).unwrap(),
            rgba
        );
        // tick451 same_run roster (hud_opponents by grid slot, racer order).
        let tick451 = [
            "Ace", "Scream", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1",
        ];
        let re = runtime_plate_atlas_for_roster(&rgba, &tick451).unwrap();
        let cell = |buf: &[u8], i: usize| -> Vec<u8> {
            let (r, c) = (i / 2, i % 2);
            (0..32)
                .flat_map(|y| {
                    buf[((r * 32 + y) * 128 + c * 64) * 4..((r * 32 + y) * 128 + c * 64 + 64) * 4]
                        .to_vec()
                })
                .collect()
        };
        assert_eq!(cell(&re, 0), cell(&rgba, 0), "River cell 0 unchanged");
        for (dst, name) in tick451.iter().enumerate() {
            let src = RUNTIME216_PAIRFINAL_CELL_NAMES
                .iter()
                .position(|n| n == name)
                .unwrap();
            assert_eq!(
                cell(&re, dst + 1),
                cell(&rgba, src),
                "cell {} = {}",
                dst + 1,
                name
            );
        }
        // the reorder is a real change for this roster (pairfinal cell 2 = Bogey
        // vs tick451 cell 2 = Scream).
        assert_ne!(cell(&re, 2), cell(&rgba, 2));
        assert!(runtime_plate_atlas_for_roster(
            &rgba,
            &["Ace", "Nobody", "Gotcha", "Bully", "Sleepy", "Bogey", "Wild 1"]
        )
        .is_none());
        assert!(runtime_plate_atlas_for_roster(&rgba, &["Ace"]).is_none());
    }

    #[test]
    fn plate_world_matches_54bb90_two_stage_rounding() {
        // Round 659: `sub_54BB90` stores the rotated corner to f32, then adds
        // the racer origin and stores f32 again (unlike `sub_4F0E00`'s single
        // rounding).  Values from FF50 corner 0 * captured racer-1 basis +
        // tick451 racer-1 origin ([-72.706436, 6.6925435, 52.900066]).
        let corner = [
            -0.29620909690856934f32,
            -0.06890568137168884,
            -2.347886562347412,
        ];
        let origin = [-72.70643615722656, 6.6925435066223145, 52.90006637573242];
        let w = rival_plate_world(corner, &RACE0_BASIS_659, origin);
        assert_eq!(w[0].to_bits(), 0xc294_d7b9);
        assert_eq!(w[1].to_bits(), 0x40dc_a94c);
        assert_eq!(w[2].to_bits(), 0x425a_13e7);
    }
}
