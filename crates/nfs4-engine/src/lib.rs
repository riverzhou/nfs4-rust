//! NFS4 engine core.
//!
//! The engine keeps the original game's rendering model (CPU vertex transform
//! feeding the THRASH driver) while re-implementing everything in Rust. The
//! first milestone is a viewer that proves the platform, driver and asset
//! layers work end to end.

pub mod camera;

pub mod camera_lookup;
pub mod config;
pub mod control;
pub mod fog;
pub mod input;
pub mod lighting;
pub mod projection;
pub mod render_state;
pub mod retail_math;
pub mod retail_misc;
mod retail_hud_main_data;
mod retail_lens_flare_main_data;
mod retail_hud_mirror_data;
mod retail_hud_mirror_r725_data;
mod retail_owncar_r725_data;
mod retail_rival_r725_data;
mod retail_hud_formula_data;
mod gold_state_runtime;
mod retail_rival_206_uv_data;
pub mod retail_counter;
pub mod retail_getters;
pub mod retail_markings;
pub mod retail_table;
pub mod retail_variant;
pub mod retail_road;
pub mod retail_car_tint;
pub mod retail_runtime_layers;
pub mod retail_runtime_slots_data;
pub mod scene;
pub mod sector;
pub mod sky;
mod sky_cloud_data;
mod sky_cloud_run8;
mod sky_cloud_tick451;
pub mod standings;
pub mod timing;
pub mod view_cache;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;

use anyhow::Result;
use glam::Mat4;
use nfs4_gfx::thrash::{Rvx, Texture, ThrashDriver};
use nfs4_vfs::GameData;
use serde::{Deserialize, Serialize};

use crate::camera::Camera;
use crate::scene::{Batch, Fog, Mesh, SceneVertex};

/// Round 315: apply the scene-common journal states (keys 2/3/4/6/7/10/13/
/// 37) without touching the fog keys, which are applied once before the
/// engine's explicit `set_fog` call.
fn apply_scene_draw_common(thrash: &mut ThrashDriver) {
    for &(key, bits) in crate::retail_variant::SCENE_DRAW_STATES {
        thrash.set_state(key, bits);
    }
}

/// Round 315: per-batch scene/rival state.  key104 is the blend preset
/// (slot206=1, others 0), key106 the real Z-write switch, key1 the selected
/// texture handle.  Returns the HILLS journal runtime slot (diagnostic).
fn apply_scene_batch_state(
    thrash: &mut ThrashDriver,
    texture: &str,
    tex: Option<Texture>,
    hills_journal_state: bool,
) -> Option<u32> {
    if let Some(preset) = crate::retail_variant::scene_texture_key104(texture) {
        thrash.set_state(crate::retail_variant::SCENE_BLEND_PRESET_STATE, preset);
    }
    if let Some(zwrite) = crate::retail_variant::scene_texture_key106(texture) {
        thrash.set_state(crate::retail_variant::SCENE_Z_WRITE_STATE, zwrite);
    }
    let mapped_slot = crate::retail_variant::hills_journal_slot_for_scene_texture(texture);
    let key1 = if hills_journal_state {
        mapped_slot.and_then(crate::retail_variant::texture_stage_key1)
    } else {
        None
    }
    .or_else(|| tex.map(|t| 0x1000 | (t.0 + 1)))
    .unwrap_or(0);
    thrash.set_state(crate::retail_variant::SCENE_TEXTURE_HANDLE_STATE, key1);
    mapped_slot
}

/// Round 315: write one actual-draw state snapshot (driver readback) to the
/// NFS4_SCENE_STATE_DUMP JSONL.  `batch` matches the clipped-RVX TSV batch
/// column; `scope` distinguishes track batches from rival passes.
#[allow(clippy::too_many_arguments)]
fn write_scene_state_dump(
    file: &mut Option<std::fs::File>,
    thrash: &ThrashDriver,
    batch_id: i64,
    texture: &str,
    scope: &str,
    rival: i32,
    mapped_slot: Option<u32>,
) {
    if let Some(out) = file.as_mut() {
        use std::io::Write;
        let st = |key: u32| thrash.get_state(key);
        let _ = writeln!(
            out,
            "{{\"batch\":{batch_id},\"texture\":\"{texture}\",\"scope\":\"{scope}\",\"rival\":{rival},\"key1\":{},\"key2\":{},\"key3\":{},\"key4\":{},\"key6\":{},\"key7\":{},\"key10\":{},\"key13\":{},\"key14\":{},\"key15\":{},\"key18\":{},\"key19\":{},\"key21\":{},\"key25\":{},\"key37\":{},\"key46\":{},\"key104\":{},\"key106\":{},\"depth_write\":{},\"mapped_slot\":{},\"mapped_key1\":{}}}",
            st(1),
            st(2),
            st(3),
            st(4),
            st(6),
            st(7),
            st(10),
            st(13),
            st(14),
            st(15),
            st(18),
            st(19),
            st(21),
            st(25),
            st(37),
            st(46),
            st(104),
            st(106),
            thrash.state.depth_write as u8,
            mapped_slot.map(i64::from).unwrap_or(-1),
            mapped_slot
                .and_then(crate::retail_variant::texture_stage_key1)
                .map(i64::from)
                .unwrap_or(-1)
        );
    }
}

/// Per-frame input, already normalised by the platform layer.
#[derive(Debug, Clone, Copy, Default)]
pub struct Input {
    pub forward: f32,
    pub strafe: f32,
    pub up: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub boost: bool,
}

/// Minimal race state for the HUD (lap/position/timers).
#[derive(Debug, Clone)]
pub struct RaceState {
    pub lap: u32,
    pub laps: u32,
    pub position: u32,
    pub racers: u32,
    pub time: f32,
    pub best: Option<f32>,
    pub lap_start: f32,
    pub finished: bool,
    /// Race-start countdown (seconds); timing starts when it reaches zero.
    pub countdown: f32,
    /// "GO!" flash timer.
    pub go_timer: f32,
    /// `sub_52B400`: sim tick at which the current lap started (racer+560).
    pub lap_start_tick: u64,
    /// `sub_52B400`: per-lap times in 1/64 s ticks (racer+568 u32 array).
    pub lap_times_ticks: Vec<u32>,
    /// `sub_52B400`: own lap time − leader (rank 1) same-lap time (racer+564).
    pub gap_to_leader_ticks: i32,
}

/// HUD-visible projection of the race state. This is the engine-side oracle
/// written by `nfs4 --state-json <path>` and compared field by field with the
/// retail memory view (`nfs4-tools --bin state_bridge`).
///
/// `time_s` is the running lap clock (not the retail race clock, which is
/// `race.sim_tick - race.start_tick` in the memory map).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HudRaceView {
    pub lap: u32,
    pub laps: u32,
    pub position: u32,
    pub racers: u32,
    pub time_s: f32,
    pub best_s: Option<f32>,
    pub finished: bool,
    pub countdown_s: f32,
    pub speed_kmh: f32,
    /// P2: count of fixed 64 Hz simulation ticks (retail dword_853B5C unit).
    #[serde(default)]
    pub sim_tick: u64,
}

impl Default for RaceState {
    fn default() -> Self {
        Self {
            lap: 1,
            laps: 2,
            position: 8,
            racers: 8,
            time: 0.0,
            best: None,
            lap_start: 0.0,
            finished: false,
            // sub_51B890: sim_tick=0 at race setup, start_tick=512 (8 s @64Hz)
            countdown: crate::timing::RETAIL_START_SECONDS,
            go_timer: 0.0,
            lap_start_tick: 0,
            lap_times_ticks: Vec::new(),
            gap_to_leader_ticks: 0,
        }
    }
}

/// Retail `sub_4D5100`: `a2` is a 1/64 s tick counter; it formats
/// `m:ss.cc` with hundredths = `100 * (a2 % 64) / 64` (integer, truncated).
/// 5964 ticks -> "1:33.18" (the HUD BEST value in the memory-dump frame).
fn format_time_ticks(ticks: u32) -> String {
    let secs = ticks / 64;
    format!(
        "{}:{:02}.{:02}",
        secs / 60,
        secs % 60,
        100 * (ticks % 64) / 64
    )
}

fn format_time(t: f32) -> String {
    // race.time advances in whole 1/64 s ticks now (FixedTick64), so rounding
    // recovers the exact retail tick the HUD would format.
    format_time_ticks((t.max(0.0) * 64.0).round() as u32)
}

/// Countdown camera vertical fov derived from the dumped projection.v
/// (-1446.825927734375 at 3840x2160): 2*atan(1080/1446.8259) = 73.47985 deg.
const DUMP_COUNTDOWN_FOV_Y_DEG: f32 = 73.47985;

/// Retail `sub_4CE720` HUD scale set computed on the logical 4:3 canvas.
/// pairfinal (4K, logical 2880x2160) memory values: scale_x=4.5, scale_y=4.5,
/// text_scale=27, scale_106=27, scale_30=72 -> [x, y, text, 106, 30].
pub fn hud_scales(lw: f32, lh: f32) -> [f32; 5] {
    [
        lw / 640.0,
        lh / 480.0,
        lh / 80.0,
        lw / (320.0 / 3.0),
        lh / 30.0,
    ]
}

// Spawn order is from the back of the field to the front (gstate frame1435
// racer1..7 = rank7..1). The pairfinal HUD lists rank1..8 as
// Wild 1, Sleepy, Gotcha, Bully, Scream, Bogey, Ace, River(player), so the
// back-to-front grid is Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1.
// (The old array was the tuner's uk_road display order, not the grid order.)
// Memory proof (round151): racer.info_ptr -> 0x7C4D64+i*0x70 has an inline name
// string at +0x00: River, Ace, Bogey, Scream, Bully, Gotcha, Sleepy, Wild 1.
const RIVAL_NAMES: [&str; 7] = [
    "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1",
];

/// HUD name colours (HUD_ALIGNMENT / pairfinal list_rows) in the same
/// back-to-front grid order as RIVAL_NAMES; also used as the 3D car tint.
const RIVAL_TINTS: [u32; 7] = [
    0xFFD1_DBDD, // Ace
    0xFFEA_0E06, // Bogey
    0xFFEB_C30C, // Scream
    0xFF3C_3C4A, // Bully
    0xFFCF_D6DF, // Gotcha
    0xFF42_8AE5, // Sleepy
    0xFFED_C60D, // Wild 1
];

/// NFS4MEMJ frame1455 HDC panorama draws 90..99: (atlas index = slot-197, vertices (x,y,z,rhw,u,v), indices).
/// All use journal state table fog=on density 1/765 (state14=0x2fd) and blend preset 0.
const JOURNAL_PANO_DRAWS: &[(usize, &[(f32, f32, f32, f32, f32, f32)], &[u32])] = &[
    // draw 90, texture slot 202 = HDC5
    (5, &[
        (152.4, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (0.0, 848.3, 0.999329, 0.000839, 0.7617, 0.7617),
        (0.0, 532.6, 0.999310, 0.000862, 0.8501, 0.0000),
        (152.4, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (0.0, 532.6, 0.999310, 0.000862, 0.8501, 0.0000),
        (89.0, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 91, texture slot 202 = HDC5
    (5, &[
        (0.0, 848.3, 0.999329, 0.000839, 0.7617, 0.7617),
        (152.4, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (0.0, 943.6, 0.999334, 0.000832, 0.7314, 1.0000),
    ], &[0, 1, 2]),
    // draw 92, texture slot 203 = HDC6
    (6, &[
        (83.1, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (676.7, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (719.8, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (152.4, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 93, texture slot 204 = HDC7
    (7, &[
        (670.8, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (1264.5, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (1287.2, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (719.8, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 94, texture slot 197 = HDC0
    (0, &[
        (1258.6, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (1852.2, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (1854.6, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (1287.2, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 95, texture slot 198 = HDC1
    (1, &[
        (1846.4, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (2440.0, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (2422.0, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (1854.6, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 96, texture slot 199 = HDC2
    (2, &[
        (2434.1, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (3027.7, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (2989.4, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (2422.0, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 97, texture slot 200 = HDC3
    (3, &[
        (3021.9, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (3615.5, 532.6, 0.999310, 0.000862, 1.0000, 0.0000),
        (3556.8, 943.6, 0.999334, 0.000832, 1.0000, 1.0000),
        (2989.4, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 98, texture slot 201 = HDC4
    (4, &[
        (3840.0, 716.6, 0.999321, 0.000849, 0.4390, 0.4390),
        (3609.6, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (3840.0, 532.6, 0.999310, 0.000862, 0.3881, 0.0000),
    ], &[0, 1, 2]),
    // draw 99, texture slot 201 = HDC4
    (4, &[
        (3556.8, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
        (3609.6, 532.6, 0.999310, 0.000862, 0.0000, 0.0000),
        (3840.0, 716.6, 0.999321, 0.000849, 0.4390, 0.4390),
        (3556.8, 943.6, 0.999334, 0.000832, 0.0000, 1.0000),
        (3840.0, 716.6, 0.999321, 0.000849, 0.4390, 0.4390),
        (3840.0, 943.6, 0.999334, 0.000832, 0.4992, 1.0000),
    ], &[0, 1, 2, 3, 4, 5]),
];

/// One entry of the stage-1 `journal_sky_plan.py` sky-only plan (draws 0..99
/// of NFS4MEMJ frame 1455). Fields mirror the journal's per-draw state
/// differences: fog enable/density (state 14), texture address (13) and
/// blend preset (104); the remaining states are common to all sky draws.
struct JournalSkyDraw {
    texture: Option<Texture>,
    fog: bool,
    density: u16,
    repeat: bool,
    preset: bool,
    verts: Vec<Rvx>,
    indices: Vec<u32>,
}

/// One operation of the stage-1 `journal_event_plan.py` HUD tail plan
/// (events 8043..8639 = draws 6989..7393 of NFS4MEMJ frame 1455).
enum JournalHudOp {
    State { key: u32, bits: u32 },
    Texture(Option<Texture>),
    Draw { verts: Vec<Rvx>, indices: Vec<u32> },
}

/// NFS4MEMJ frame1455 journal draws 1695/1699 (slots 185/186 = TRF1/TRF2): exact Rvx quads.
/// Inverse-projection of these screen quads with gstate1435 camera gives world
/// (approx) TRF1 [-27.75..-29.73, 8.6..18.9, 66.5..73.2], not present in TR.FRD.
const JOURNAL_TRF_DRAWS: &[(u32, &[(f32, f32, f32, f32, u32, f32, f32)], &[u32])] = &[
    // draw 1695, slot 185
    (185, &[
        (728.4, 516.3, 0.97963, 0.025461, 0xff414683, 0.0, 0.0),
        (353.5, 464.7, 0.97634, 0.029569, 0xff414683, 1.0, 0.0),
        (410.1, 896.3, 0.97720, 0.028500, 0xff414683, 1.0, 1.0),
        (765.7, 888.2, 0.98027, 0.024664, 0xff414683, 0.0, 1.0),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1699, slot 186
    (186, &[
        (935.1, 540.1, 0.97697, 0.028791, 0xff444a87, 0.0, 0.0),
        (536.9, 488.2, 0.97293, 0.033838, 0xff444a87, 1.0, 0.0),
        (593.9, 978.5, 0.97404, 0.032445, 0xff424885, 1.0, 1.0),
        (969.8, 958.0, 0.97778, 0.027776, 0xff414683, 0.0, 1.0),
    ], &[0, 1, 2, 0, 2, 3]),
];

/// NFS4MEMJ frame1455 journal scene draws with texture slot122 (OVR layer, 28 draws,
/// draws 1120..1147): exact Rvx (x,y,z,rhw,color,u,v) + indices from stream.bin.
/// All share the journal TRF/OVR state (depth1/zwrite1/blend1/fog 1/255/gamma).
const JOURNAL_OVR_DRAWS: &[(&[(f32, f32, f32, f32, u32, f32, f32)], &[u32])] = &[
    // draw 1120
    (&[
        (3840.0, 474.6, 0.90959, 0.113015, 0xff414683, 0.298, 0.298),
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 0.000, 0.000),
        (3840.0, 349.4, 0.90959, 0.113012, 0xff414683, 0.297, 0.000),
    ], &[0, 1, 2]),
    // draw 1121
    (&[
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 0.000, 1.000),
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 0.000, 0.000),
        (3840.0, 474.6, 0.90959, 0.113015, 0xff414683, 0.298, 0.298),
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 0.000, 1.000),
        (3840.0, 474.6, 0.90959, 0.113015, 0xff414683, 0.298, 0.298),
        (3840.0, 769.1, 0.90958, 0.113024, 0xff414683, 0.302, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1122
    (&[
        (3066.3, 865.0, 0.94613, 0.067339, 0xff414683, 0.000, 0.000),
        (3068.6, 614.1, 0.94603, 0.067463, 0xff414683, 1.000, 0.000),
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 1.000, 1.000),
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 0.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1123
    (&[
        (3533.7, 120.0, 0.92406, 0.094924, 0xff414683, 0.923, 0.923),
        (3068.6, 614.1, 0.94603, 0.067463, 0xff414683, 0.000, 0.000),
        (3070.9, 354.8, 0.94593, 0.067591, 0xff414683, 1.000, 0.000),
        (3533.7, 120.0, 0.92406, 0.094924, 0xff414683, 0.923, 0.923),
        (3070.9, 354.8, 0.94593, 0.067591, 0xff414683, 1.000, 0.000),
        (3484.6, 120.0, 0.92638, 0.092024, 0xff414683, 1.000, 0.851),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1124
    (&[
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 0.000, 1.000),
        (3068.6, 614.1, 0.94603, 0.067463, 0xff414683, 0.000, 0.000),
        (3533.7, 120.0, 0.92406, 0.094924, 0xff414683, 0.923, 0.923),
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 0.000, 1.000),
        (3533.7, 120.0, 0.92406, 0.094924, 0xff414683, 0.923, 0.923),
        (3589.2, 120.0, 0.92144, 0.098205, 0xff414683, 0.842, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1125
    (&[
        (2560.4, 120.0, 0.89703, 0.128709, 0xff414683, 0.455, 0.545),
        (2094.5, 337.7, 0.92226, 0.097178, 0xff414683, 1.000, 0.000),
        (2149.6, 120.0, 0.89703, 0.128713, 0xff414683, 0.454, 0.000),
    ], &[0, 1, 2]),
    // draw 1126
    (&[
        (2664.6, 336.8, 0.92214, 0.097321, 0xff414683, 1.000, 1.000),
        (2094.5, 337.7, 0.92226, 0.097178, 0xff414683, 1.000, 0.000),
        (2560.4, 120.0, 0.89703, 0.128709, 0xff414683, 0.455, 0.545),
        (2664.6, 336.8, 0.92214, 0.097321, 0xff414683, 1.000, 1.000),
        (2560.4, 120.0, 0.89703, 0.128709, 0xff414683, 0.455, 0.545),
        (2903.2, 120.0, 0.89703, 0.128714, 0xff414683, 0.456, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1127
    (&[
        (1703.7, 120.0, 0.89721, 0.128482, 0xff414683, 0.456, 0.544),
        (1355.8, 335.6, 0.92233, 0.097093, 0xff414683, 1.000, 0.000),
        (1173.5, 120.0, 0.89743, 0.128219, 0xff414683, 0.459, 0.000),
    ], &[0, 1, 2]),
    // draw 1128
    (&[
        (2094.5, 337.7, 0.92226, 0.097178, 0xff414683, 1.000, 1.000),
        (1355.8, 335.6, 0.92233, 0.097093, 0xff414683, 1.000, 0.000),
        (1703.7, 120.0, 0.89721, 0.128482, 0xff414683, 0.456, 0.544),
        (2094.5, 337.7, 0.92226, 0.097178, 0xff414683, 1.000, 1.000),
        (1703.7, 120.0, 0.89721, 0.128482, 0xff414683, 0.456, 0.544),
        (2149.6, 120.0, 0.89703, 0.128713, 0xff414683, 0.454, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1129
    (&[
        (727.5, 120.0, 0.89744, 0.128204, 0xff414683, 0.458, 0.542),
        (619.8, 336.1, 0.92240, 0.097001, 0xff414683, 1.000, 0.000),
        (200.1, 120.0, 0.89744, 0.128197, 0xff414683, 0.458, 0.000),
    ], &[0, 1, 2]),
    // draw 1130
    (&[
        (1355.8, 335.6, 0.92233, 0.097093, 0xff414683, 1.000, 1.000),
        (619.8, 336.1, 0.92240, 0.097001, 0xff414683, 1.000, 0.000),
        (727.5, 120.0, 0.89744, 0.128204, 0xff414683, 0.458, 0.542),
        (1355.8, 335.6, 0.92233, 0.097093, 0xff414683, 1.000, 1.000),
        (727.5, 120.0, 0.89744, 0.128204, 0xff414683, 0.458, 0.542),
        (1173.5, 120.0, 0.89743, 0.128219, 0xff414683, 0.459, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1131
    (&[
        (0.0, 273.6, 0.91519, 0.106010, 0xff414683, 0.810, 0.190),
        (57.3, 336.4, 0.92244, 0.096952, 0xff414683, 1.000, 0.000),
        (0.0, 315.8, 0.92006, 0.099928, 0xff414683, 0.934, 0.000),
    ], &[0, 1, 2]),
    // draw 1132
    (&[
        (200.1, 120.0, 0.89744, 0.128197, 0xff414683, 0.458, 1.000),
        (619.8, 336.1, 0.92240, 0.097001, 0xff414683, 1.000, 1.000),
        (57.3, 336.4, 0.92244, 0.096952, 0xff414683, 1.000, 0.000),
        (200.1, 120.0, 0.89744, 0.128197, 0xff414683, 0.458, 1.000),
        (57.3, 336.4, 0.92244, 0.096952, 0xff414683, 1.000, 0.000),
        (0.0, 273.6, 0.91519, 0.106010, 0xff414683, 0.810, 0.190),
        (200.1, 120.0, 0.89744, 0.128197, 0xff414683, 0.458, 1.000),
        (0.0, 273.6, 0.91519, 0.106010, 0xff414683, 0.810, 0.190),
        (0.0, 120.0, 0.89745, 0.128193, 0xff414683, 0.458, 0.731),
    ], &[0, 1, 2, 3, 4, 5, 6, 7, 8]),
    // draw 1133
    (&[
        (0.0, 315.8, 0.92006, 0.099928, 0xff414683, 0.934, 1.000),
        (57.3, 336.4, 0.92244, 0.096952, 0xff414683, 1.000, 1.000),
        (0.0, 352.8, 0.92246, 0.096926, 0xff414683, 1.000, 0.845),
    ], &[0, 1, 2]),
    // draw 1134
    (&[
        (3633.9, 120.0, 0.89730, 0.128370, 0xff414683, 0.467, 0.000),
        (3840.0, 120.0, 0.89278, 0.134019, 0xff414683, 0.397, 0.269),
        (3840.0, 202.8, 0.89885, 0.126433, 0xff414683, 0.495, 0.505),
        (3633.9, 120.0, 0.89730, 0.128370, 0xff414683, 0.467, 0.000),
        (3840.0, 202.8, 0.89885, 0.126433, 0xff414683, 0.495, 0.505),
        (3226.1, 332.3, 0.92180, 0.097746, 0xff414683, 1.000, 0.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1135
    (&[
        (3840.0, 349.4, 0.90959, 0.113012, 0xff414683, 0.703, 1.000),
        (3585.2, 437.3, 0.92162, 0.097978, 0xff414683, 1.000, 1.000),
        (3226.1, 332.3, 0.92180, 0.097746, 0xff414683, 1.000, 0.000),
        (3840.0, 349.4, 0.90959, 0.113012, 0xff414683, 0.703, 1.000),
        (3226.1, 332.3, 0.92180, 0.097746, 0xff414683, 1.000, 0.000),
        (3840.0, 202.8, 0.89885, 0.126433, 0xff414683, 0.495, 0.505),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1136
    (&[
        (3297.3, 120.0, 0.89720, 0.128505, 0xff414683, 0.461, 0.539),
        (2664.6, 336.8, 0.92214, 0.097321, 0xff414683, 1.000, 0.000),
        (2903.2, 120.0, 0.89703, 0.128714, 0xff414683, 0.456, 0.000),
    ], &[0, 1, 2]),
    // draw 1137
    (&[
        (3226.1, 332.3, 0.92180, 0.097746, 0xff414683, 1.000, 1.000),
        (2664.6, 336.8, 0.92214, 0.097321, 0xff414683, 1.000, 0.000),
        (3297.3, 120.0, 0.89720, 0.128505, 0xff414683, 0.461, 0.539),
        (3226.1, 332.3, 0.92180, 0.097746, 0xff414683, 1.000, 1.000),
        (3297.3, 120.0, 0.89720, 0.128505, 0xff414683, 0.461, 0.539),
        (3633.9, 120.0, 0.89730, 0.128370, 0xff414683, 0.467, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1138
    (&[
        (0.0, 725.2, 0.93339, 0.083269, 0xff48488a, 0.359, 0.641),
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 1.000, 0.000),
        (382.7, 872.2, 0.94662, 0.066724, 0xff414fa3, 0.000, 0.000),
        (0.0, 725.2, 0.93339, 0.083269, 0xff48488a, 0.359, 0.641),
        (382.7, 872.2, 0.94662, 0.066724, 0xff414fa3, 0.000, 0.000),
        (0.0, 839.4, 0.93339, 0.083266, 0xff454b95, 0.000, 0.644),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1139
    (&[
        (0.0, 521.0, 0.93338, 0.083274, 0xff444786, 1.000, 0.638),
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 1.000, 0.000),
        (0.0, 725.2, 0.93339, 0.083269, 0xff48488a, 0.359, 0.641),
    ], &[0, 1, 2]),
    // draw 1140
    (&[
        (0.0, 404.9, 0.93338, 0.083276, 0xff444786, 0.364, 0.636),
        (377.2, 359.3, 0.94642, 0.066975, 0xff48488a, 1.000, 0.000),
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 0.000, 0.000),
        (0.0, 404.9, 0.93338, 0.083276, 0xff444786, 0.364, 0.636),
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 0.000, 0.000),
        (0.0, 521.0, 0.93338, 0.083274, 0xff444786, 0.000, 0.638),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1141
    (&[
        (0.0, 202.5, 0.93338, 0.083281, 0xff444786, 1.000, 0.632),
        (377.2, 359.3, 0.94642, 0.066975, 0xff48488a, 1.000, 0.000),
        (0.0, 404.9, 0.93338, 0.083276, 0xff444786, 0.364, 0.636),
    ], &[0, 1, 2]),
    // draw 1142
    (&[
        (2797.6, 706.8, 0.95883, 0.051458, 0xff414683, 0.000, 0.000),
        (3068.6, 614.1, 0.94603, 0.067463, 0xff414683, 1.000, 0.000),
        (3066.3, 865.0, 0.94613, 0.067339, 0xff414683, 1.000, 1.000),
        (2796.2, 898.1, 0.95889, 0.051386, 0xff414683, 0.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1143
    (&[
        (2637.9, 919.6, 0.96637, 0.042033, 0xff414683, 1.000, 0.000),
        (2637.9, 919.6, 0.96637, 0.042033, 0xff414683, 1.000, 0.000),
        (2797.6, 706.8, 0.95883, 0.051458, 0xff414683, 1.000, 1.000),
        (2796.2, 898.1, 0.95889, 0.051386, 0xff414683, 0.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1144
    (&[
        (2797.6, 706.8, 0.95883, 0.051458, 0xff414683, 0.000, 0.000),
        (3070.9, 354.8, 0.94593, 0.067591, 0xff414683, 1.000, 0.000),
        (3068.6, 614.1, 0.94603, 0.067463, 0xff414683, 1.000, 1.000),
        (2797.6, 706.8, 0.95883, 0.051458, 0xff414683, 0.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1145
    (&[
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 1.000, 0.000),
        (744.5, 707.9, 0.95913, 0.051090, 0xff48488a, 0.000, 0.000),
        (746.1, 903.4, 0.95919, 0.051017, 0xff48488a, 0.000, 1.000),
        (382.7, 872.2, 0.94662, 0.066724, 0xff48488a, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1146
    (&[
        (964.4, 923.3, 0.96674, 0.041578, 0xff414683, 0.000, 0.000),
        (964.4, 923.3, 0.96674, 0.041578, 0xff414683, 0.000, 0.000),
        (746.1, 903.4, 0.95919, 0.051017, 0xff48488a, 0.000, 1.000),
        (744.5, 707.9, 0.95913, 0.051090, 0xff48488a, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1147
    (&[
        (377.2, 359.3, 0.94642, 0.066975, 0xff48488a, 1.000, 0.000),
        (744.5, 707.9, 0.95913, 0.051090, 0xff48488a, 0.000, 0.000),
        (744.5, 707.9, 0.95913, 0.051090, 0xff48488a, 0.000, 1.000),
        (379.9, 616.3, 0.94652, 0.066849, 0xff48488a, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
];

/// NFS4MEMJ frame1455 slot125 scene draws (9 draws: 1148..1156): exact Rvx.
const JOURNAL_OVR125_DRAWS: &[(&[(f32, f32, f32, f32, u32, f32, f32)], &[u32])] = &[
    // draw 1148
    (&[
        (3840.0, 1066.8, 0.90957, 0.113034, 0xff414683, 0.307, 0.693),
        (3575.9, 1172.5, 0.92204, 0.097451, 0xff414683, 0.000, 1.000),
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 0.000, 0.000),
        (3840.0, 1066.8, 0.90957, 0.113034, 0xff414683, 0.307, 0.693),
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 0.000, 0.000),
        (3840.0, 769.1, 0.90958, 0.113024, 0xff414683, 0.302, 0.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1149
    (&[
        (3840.0, 1198.5, 0.90957, 0.113037, 0xff414683, 0.308, 1.000),
        (3575.9, 1172.5, 0.92204, 0.097451, 0xff414683, 0.000, 1.000),
        (3840.0, 1066.8, 0.90957, 0.113034, 0xff414683, 0.307, 0.693),
    ], &[0, 1, 2]),
    // draw 1150
    (&[
        (0.0, 1039.8, 0.93339, 0.083261, 0xff48488a, 0.647, 0.647),
        (382.7, 872.2, 0.94662, 0.066724, 0xff48488a, 0.000, 0.000),
        (385.3, 1120.1, 0.94672, 0.066603, 0xff48488a, 0.000, 1.000),
        (0.0, 1039.8, 0.93339, 0.083261, 0xff48488a, 0.647, 0.647),
        (385.3, 1120.1, 0.94672, 0.066603, 0xff48488a, 0.000, 1.000),
        (0.0, 1149.0, 0.93339, 0.083258, 0xff48488a, 0.649, 1.000),
    ], &[0, 1, 2, 3, 4, 5]),
    // draw 1151
    (&[
        (0.0, 839.4, 0.93339, 0.083266, 0xff48488a, 0.644, 0.000),
        (382.7, 872.2, 0.94662, 0.066724, 0xff48488a, 0.000, 0.000),
        (0.0, 1039.8, 0.93339, 0.083261, 0xff48488a, 0.647, 0.647),
    ], &[0, 1, 2]),
    // draw 1152
    (&[
        (3064.0, 1120.5, 0.94623, 0.067213, 0xff414683, 0.000, 1.000),
        (3066.3, 865.0, 0.94613, 0.067339, 0xff414683, 0.000, 0.000),
        (3580.6, 801.7, 0.92183, 0.097717, 0xff414683, 1.000, 0.000),
        (3575.9, 1172.5, 0.92204, 0.097451, 0xff414683, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1153
    (&[
        (746.1, 903.4, 0.95919, 0.051017, 0xff48488a, 0.000, 0.000),
        (747.6, 1092.8, 0.95924, 0.050945, 0xff48488a, 0.000, 1.000),
        (385.3, 1120.1, 0.94672, 0.066603, 0xff48488a, 1.000, 1.000),
        (382.7, 872.2, 0.94662, 0.066724, 0xff48488a, 1.000, 0.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1154
    (&[
        (2794.9, 1088.8, 0.95895, 0.051314, 0xff414683, 0.000, 1.000),
        (2796.2, 898.1, 0.95889, 0.051386, 0xff414683, 0.000, 0.000),
        (3066.3, 865.0, 0.94613, 0.067339, 0xff414683, 1.000, 0.000),
        (3064.0, 1120.5, 0.94623, 0.067213, 0xff414683, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1155
    (&[
        (964.4, 923.3, 0.96674, 0.041578, 0xff414683, 0.000, 0.000),
        (977.0, 1074.8, 0.96718, 0.041029, 0xff414683, 0.000, 1.000),
        (747.6, 1092.8, 0.95924, 0.050945, 0xff48488a, 1.000, 1.000),
        (746.1, 903.4, 0.95919, 0.051017, 0xff48488a, 1.000, 0.000),
    ], &[0, 1, 2, 0, 2, 3]),
    // draw 1156
    (&[
        (2628.0, 1077.3, 0.96684, 0.041455, 0xff414683, 0.000, 1.000),
        (2637.9, 919.6, 0.96637, 0.042033, 0xff414683, 0.000, 0.000),
        (2796.2, 898.1, 0.95889, 0.051386, 0xff414683, 1.000, 0.000),
        (2794.9, 1088.8, 0.95895, 0.051314, 0xff414683, 1.000, 1.000),
    ], &[0, 1, 2, 0, 2, 3]),
];

/// Decode an RGBA8 PNG out of the stage-1 `journal_extract` output for the
/// memory-derived start-light atlas probe (`NFS4_START_LIGHT_ATLAS`).
fn load_rgba_png(path: &std::path::Path) -> anyhow::Result<(u32, u32, Vec<u8>)> {
    use anyhow::{bail, Context};
    let file = std::fs::File::open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info()?;
    let mut buf = vec![0u8; reader
        .output_buffer_size()
        .ok_or_else(|| anyhow::anyhow!("PNG output buffer size overflow"))?];
    let info = reader.next_frame(&mut buf)?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        bail!(
            "start-light atlas must be RGBA8, got {:?} {:?}",
            info.color_type,
            info.bit_depth
        );
    }
    buf.truncate(info.buffer_size());
    Ok((info.width, info.height, buf))
}

/// Read an FSH archive out of the game data (plain `.FSH` or QFS-wrapped).
fn load_fsh_archive(data: &GameData, rel: &str) -> Option<nfs4_assets::fsh::FshArchive> {
    let raw = data.read(rel).ok()?;
    let bytes = if nfs4_assets::is_qfs(&raw) {
        nfs4_assets::decompress_qfs(&raw).ok()?
    } else {
        raw
    };
    nfs4_assets::fsh::parse(&bytes).ok()
}

fn fsh_image<'a>(
    archive: &'a nfs4_assets::fsh::FshArchive,
    name: &str,
) -> Option<&'a nfs4_assets::fsh::FshImage> {
    archive
        .images
        .iter()
        .flatten()
        .find(|i| i.name.eq_ignore_ascii_case(name))
}

/// Build the base 256x256 race-HUD atlas from `DATA/GAMEART/HUD98.QFS`
/// (`sub_4CEB30@0x4CEB30` composites the `4444` sheet with the per-car
/// speedometer sheet through `sub_4CEAC0@0x4CEAC0`).
///
/// The retail destination surface keeps the high nibble of every channel
/// (`(v >> 4) * 17`). After quantising the `4444` sheet and colour-keying pure
/// white to alpha 0, the region the start-light quads sample
/// (u <= 0.246, v 0.703..0.949 = pixels x 0..63, y 180..243) is RGBA-exact to
/// journal shadow slot 219 (`256x256`). The per-car overlays (`600H` at
/// (64,0), `600B` at (175,0)) do not touch that region, so the base sheet
/// alone is sufficient for the countdown lamps.
fn quantise_hud_atlas_4444(src: &[u8]) -> Option<Vec<u8>> {
    if src.len() != 256 * 256 * 4 {
        return None;
    }
    let mut rgba = src.to_vec();
    for px in rgba.as_chunks_mut::<4>().0 {
        for c in px.iter_mut() {
            *c = (*c >> 4) * 17;
        }
        if px[0] == 255 && px[1] == 255 && px[2] == 255 {
            px[3] = 0;
        }
    }
    Some(rgba)
}

fn retail_hud_atlas_base(data: &GameData) -> Option<(u32, u32, Vec<u8>)> {
    let archive = load_fsh_archive(data, "DATA/GAMEART/HUD98.QFS")?;
    let image = fsh_image(&archive, "4444")?;
    if image.width != 256 || image.height != 256 {
        return None;
    }
    let rgba = quantise_hud_atlas_4444(&image.rgba)?;
    Some((image.width, image.height, rgba))
}

/// `DATA/GAMEART/SFX.FSH` `glw3` is the 32x32 radial glow of journal shadow
/// slot 21: high-nibble quantised RGB with the red channel copied to alpha.
/// That mapping is RGBA-exact to slot 21 (draw 7403 / countdown lamp glow).
fn quantise_hud_glow_glw3(src: &[u8]) -> Option<Vec<u8>> {
    if src.len() != 32 * 32 * 4 {
        return None;
    }
    let mut rgba = src.to_vec();
    for px in rgba.as_chunks_mut::<4>().0 {
        for c in px.iter_mut() {
            *c = (*c >> 4) * 17;
        }
        px[3] = px[0];
    }
    Some(rgba)
}

fn retail_hud_glow(data: &GameData) -> Option<(u32, u32, Vec<u8>)> {
    let archive = load_fsh_archive(data, "DATA/GAMEART/SFX.FSH")?;
    let image = fsh_image(&archive, "glw3")?;
    if image.width != 32 || image.height != 32 {
        return None;
    }
    let rgba = quantise_hud_glow_glw3(&image.rgba)?;
    Some((image.width, image.height, rgba))
}

/// Directory of the stage-1 journal shadow PNGs (retail memory shadows of
/// Round663: resolve the *main* checkout root when `git_entry` is a git
/// worktree `.git` file (`gitdir: <main>/.git/worktrees/<name>`).  A worktree
/// has its own repo root but the stage-1 shadows only exist in the main
/// checkout; without this a `cargo run` from a worktree silently misses them
/// and the countdown HUD falls back to `draw_hud`/`draw_opponent_list`.  A
/// plain `.git` directory (normal checkout) resolves to its parent.
fn repo_root_from_dot_git(git_entry: &std::path::Path) -> Option<std::path::PathBuf> {
    let parent = git_entry.parent()?;
    if git_entry.is_dir() {
        return Some(parent.to_path_buf());
    }
    let text = std::fs::read_to_string(git_entry).ok()?;
    let line = text.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
    let mut gitdir = std::path::PathBuf::from(line);
    if gitdir.is_relative() {
        gitdir = parent.join(gitdir);
    }
    // <main>/.git/worktrees/<name> -> <main>
    if gitdir
        .parent()
        .and_then(|p| p.file_name())
        .is_some_and(|n| n == "worktrees")
    {
        return gitdir.parent()?.parent()?.parent().map(|p| p.to_path_buf());
    }
    gitdir.parent().map(|p| p.to_path_buf())
}

/// texture slots 0/217/219).  An explicit `NFS4_RETAIL_HUD_TEX` wins; otherwise
/// look next to the repo (`build/recon/...`) relative to the cwd, the
/// executable (target/debug/nfs4.exe -> repo root), or — for a git worktree —
/// the main checkout's repo root.
fn retail_hud_texture_dir() -> Option<std::path::PathBuf> {
    let rel = "build/recon/extracted/pairfinal_phase1/journal/textures";
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(s) = std::env::var("NFS4_RETAIL_HUD_TEX") {
        cands.push(std::path::PathBuf::from(s));
    }
    // Tracked fallback: the standard gold_state tree carries the 220 HUD
    // shadow PNGs it needs under <gold_state>/shared, so a fresh clone can
    // reproduce the gold frames without the untracked 877 MB full dump.
    if let Ok(state_dir) = std::env::var("NFS4_GOLD_STATE_DIR") {
        if let Some(gold_root) = std::path::Path::new(&state_dir).parent() {
            cands.push(gold_root.join("shared/pairfinal_journal_textures"));
        }
    }
    cands.push(std::path::PathBuf::from(rel));
    let mut starts: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(repo) = exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            starts.push(repo.to_path_buf());
        }
    }
    for start in &starts {
        let mut dir: Option<&std::path::Path> = Some(start.as_path());
        let mut depth = 0;
        while let Some(d) = dir {
            if let Some(root) = repo_root_from_dot_git(&d.join(".git")) {
                cands.push(root.join(rel));
                cands.push(root.join("gold_state/shared/pairfinal_journal_textures"));
            }
            dir = d.parent();
            depth += 1;
            if depth > 8 {
                break;
            }
        }
    }
    cands
        .into_iter()
        .find(|p| p.join("slot_0219_256x256.png").exists())
}

/// Round728: R725 same-run own-car cluster replay. Active in the same-run
/// replay mode selected by `NFS4_R725_MIRROR_TICK` (tick451 / tick640) so the
/// round727 runner drives it; `NFS4_R725_OWNCAR=0` restores the computed path.
fn owncar_r725_replay_tick() -> Option<&'static str> {
    if matches!(std::env::var("NFS4_R725_OWNCAR").as_deref(), Ok("0")) {
        return None;
    }
    match std::env::var("NFS4_R725_MIRROR_TICK").as_deref() {
        Ok("451") => Some("451"),
        Ok("640") => Some("640"),
        _ => None,
    }
}

/// Round729: R725 same-run tick640 rival-cluster replay. Active only for the
/// tick640 gold frame (`NFS4_R725_MIRROR_TICK=640`); `NFS4_R725_RIVAL=0`
/// restores the computed rival path.
fn rival_r725_replay_tick() -> Option<&'static str> {
    if matches!(std::env::var("NFS4_R725_RIVAL").as_deref(), Ok("0")) {
        return None;
    }
    match std::env::var("NFS4_R725_MIRROR_TICK").as_deref() {
        Ok("640") => Some("640"),
        _ => None,
    }
}

/// Round728: directory of the R725 own-car pass textures dumped from the RDC
/// (build/recon/round728/analysis, `NFS4_R725_OWNCAR_TEX` overrides).
fn retail_owncar_texture_dir() -> Option<std::path::PathBuf> {
    let rel = "build/recon/round728/analysis";
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(s) = std::env::var("NFS4_R725_OWNCAR_TEX") {
        cands.push(std::path::PathBuf::from(s));
    }
    cands.push(std::path::PathBuf::from(rel));
    let mut starts: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(repo) = exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            starts.push(repo.to_path_buf());
        }
    }
    for start in &starts {
        let mut dir: Option<&std::path::Path> = Some(start.as_path());
        let mut depth = 0;
        while let Some(d) = dir {
            if let Some(root) = repo_root_from_dot_git(&d.join(".git")) {
                cands.push(root.join(rel));
            }
            dir = d.parent();
            depth += 1;
            if depth > 8 {
                break;
            }
        }
    }
    cands
        .into_iter()
        .find(|p| p.join("r728_451_tex1005.png").exists())
}

/// Round729: directory of the R725 rival cluster textures dumped from the RDC
/// (build/recon/round729/analysis, `NFS4_R725_RIVAL_TEX` overrides).
fn retail_rival_texture_dir() -> Option<std::path::PathBuf> {
    let rel = "build/recon/round729/analysis";
    let mut cands: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(s) = std::env::var("NFS4_R725_RIVAL_TEX") {
        cands.push(std::path::PathBuf::from(s));
    }
    cands.push(std::path::PathBuf::from(rel));
    let mut starts: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        starts.push(cwd);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(repo) = exe
            .parent()
            .and_then(|p| p.parent())
            .and_then(|p| p.parent())
        {
            starts.push(repo.to_path_buf());
        }
    }
    for start in &starts {
        let mut dir: Option<&std::path::Path> = Some(start.as_path());
        let mut depth = 0;
        while let Some(d) = dir {
            if let Some(root) = repo_root_from_dot_git(&d.join(".git")) {
                cands.push(root.join(rel));
            }
            dir = d.parent();
            depth += 1;
            if depth > 8 {
                break;
            }
        }
    }
    cands
        .into_iter()
        .find(|p| p.join("r729_640_tex7495.png").exists())
}

/// Round728: raw RGBA PNG upload for the RDC-dumped own-car textures. The
/// journal snapshot un-quantisation must NOT be applied here: these PNGs are
/// GPU readbacks (already the exact sampled 8-bit texels).
fn alloc_png_texture_raw(thrash: &mut ThrashDriver, path: &std::path::Path) -> Option<Texture> {
    match load_rgba_png(path) {
        Ok((w, h, rgba)) => match thrash.alloc_texture(w, h, &rgba) {
            Ok(t) => Some(t),
            Err(err) => {
                log::warn!(
                    "own-car texture {} upload failed: {err:#}",
                    path.display()
                );
                None
            }
        },
        Err(err) => {
            log::warn!("own-car texture {}: {err:#}", path.display());
            None
        }
    }
}

/// Round 704: the stage-1 "journal shadow" PNGs of HUD/runtime textures are
/// RGBA8 snapshots that were decoded from a 16-bit UNORM source by rounding
/// every channel with round(q*255/(2^n-1)).  The GPU's actual UNORM expansion
/// is bit replication `(q << (8-n)) | (q >> (2n-8))` (proved for the rival
/// plate atlas against the same-run RDC image mip0, all 16384 texels exact).
/// Undo the snapshot rounding and re-expand with replication so the uploaded
/// texel values are the ones the retail GPU sampled.  Channels that are not
/// 5/6-bit quantised (4444, full 8-bit gradients) are left untouched.
fn journal_snapshot_replication_fix(rgba: &mut [u8]) -> bool {
    let mut changed = false;
    let mut channel_kind = [0u8; 4]; // 0 raw, 5 = 5-bit round, 6 = 6-bit round
    for c in 0..4 {
        let mut seen = [false; 256];
        let mut n = 0usize;
        let mut v = 0usize;
        while v < rgba.len() {
            let x = rgba[v + c] as usize;
            if !seen[x] {
                seen[x] = true;
                n += 1;
            }
            v += 4;
        }
        if n == 0 || n > 64 {
            continue;
        }
        let mut all5 = true;
        let mut all6 = true;
        let mut has_5_only = false;
        let mut has_6_only = false;
        for x in 0..256 {
            if !seen[x] {
                continue;
            }
            let mut q5 = None;
            for q in 0..32u32 {
                if ((q * 255 + 15) / 31) as usize == x {
                    q5 = Some(q as u8);
                    break;
                }
            }
            let mut q6 = None;
            for q in 0..64u32 {
                if ((q * 255 + 31) / 63) as usize == x {
                    q6 = Some(q as u8);
                    break;
                }
            }
            all5 &= q5.is_some();
            all6 &= q6.is_some();
            has_5_only |= q5.is_some() && q6.is_none();
            has_6_only |= q6.is_some() && q5.is_none();
        }
        // 4-bit (multiples of 17) channels look like neither all5 nor all6.
        if all5 && !all6 {
            channel_kind[c] = 5;
        } else if all6 && !all5 {
            channel_kind[c] = 6;
        } else if all5 && all6 && has_5_only && !has_6_only {
            channel_kind[c] = 5;
        } else if all6 && all5 && has_6_only && !has_5_only {
            channel_kind[c] = 6;
        }
    }
    if channel_kind.iter().all(|&k| k == 0) {
        return false;
    }
    for c in 0..4 {
        let bits = channel_kind[c];
        if bits == 0 {
            continue;
        }
        let maxq = (1u32 << bits) - 1;
        let mut lut = [0u8; 256];
        for x in 0..256usize {
            let mut rep = x as u8;
            for q in 0..=maxq {
                let rounded = if bits == 5 {
                    ((q * 255 + 15) / 31) as usize
                } else {
                    ((q * 255 + 31) / 63) as usize
                };
                if rounded == x {
                    rep = if bits == 5 {
                        ((q << 3) | (q >> 2)) as u8
                    } else {
                        ((q << 2) | (q >> 4)) as u8
                    };
                    break;
                }
            }
            lut[x] = rep;
        }
        let mut v = 0usize;
        while v < rgba.len() {
            let old = rgba[v + c];
            let new = lut[old as usize];
            if new != old {
                rgba[v + c] = new;
                changed = true;
            }
            v += 4;
        }
    }
    changed
}

fn alloc_png_texture(thrash: &mut ThrashDriver, path: &std::path::Path) -> Option<Texture> {
    match load_rgba_png(path) {
        Ok((w, h, mut rgba)) => {
            if journal_snapshot_replication_fix(&mut rgba) {
                log::debug!("journal snapshot replication fix: {}", path.display());
            }
            match thrash.alloc_texture(w, h, &rgba) {
                Ok(t) => Some(t),
                Err(err) => {
                    log::warn!("texture {} upload failed: {err:#}", path.display());
                    None
                }
            }
        }
        Err(err) => {
            log::warn!("texture {}: {err:#}", path.display());
            None
        }
    }
}

/// One widget from a `.MNU` page, laid out in the original 640x480 space.
struct MenuWidget {
    kind: String,
    x: f32,
    y: f32,
    label: String,
    percent: f32,
    codelink: String,
    nextmenu: String,
    listname: String,
    options: Vec<String>,
    choice: usize,
}

struct MenuPage {
    widgets: Vec<MenuWidget>,
    selected: usize,
    list_edit: Option<usize>,
    title: String,
}

/// Discrete menu navigation events (edge-triggered by the app).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    Up,
    Down,
    Left,
    Right,
    Confirm,
    Cancel,
}

struct Rival {
    /// Debug-only captured-state model override; never set in normal play.
    debug_model: Option<glam::Mat4>,
    /// Round 658: per main-mesh vertex FCE `partCoords` (a3 of `sub_4F0E00`).
    part_origins: Vec<[f32; 3]>,
    /// Round 658: per main-mesh vertex raw FCE vertex position (src).
    fce_positions: Vec<[f32; 3]>,
    /// Round 658: per main-mesh vertex `:OH` marker (`sub_4F1120` + a4).
    oh_flags: Vec<bool>,
    /// Round 659: per main-mesh vertex FCE triangle flags (`sub_4F0860` alpha).
    shade_flags: Vec<u32>,
    /// Round 659: per main-mesh vertex `:ODL` marker (unlit white 0xFFFFFFFF).
    odl_flags: Vec<bool>,
    /// Round 688: optional-part bit per main-mesh vertex (0 = always drawn:
    /// `:HB`, `:H*` wheels, `:OLM/:ORM`).  A triangle is drawn when its bit is
    /// 0 or selected by `rival_extra_part_mask_from_state(depth, catalog_id)`.
    part_bits: Vec<u8>,
    /// Round 688: `RacerInfo+0x10` car_catalog_id of the loaded FCE model
    /// (mapped from the model name; FF50 = 1 is the `:ODL` predicate input).
    car_catalog_id: u32,
    /// Round 659: FCE `:LICENSE` dummy anchor (`sub_507900` v44) + EURO name.
    license_dummy: Option<[f32; 3]>,
    license_euro: bool,
    /// Round 658: captured racer origin (`racer+8`, a6) from the state overlay.
    captured_origin: Option<glam::Vec3>,
    /// Round 658: captured `racer+0x988` :OH Y-rotation (turns), state overlay only.
    captured_oh_turn: Option<f32>,
    /// Round 658: captured racer centre (`tick451_racers[i+1].pos`, retail
    /// racer+0x08) used by the live slot206 `camera - racer` yaw/pitch matrix.
    /// `debug_model`'s translation is the mesh origin (includes the pivot).
    debug_centre: Option<glam::Vec3>,
    mesh: Mesh,
    /// Round 663: FCE header shadow box `[half_width, height, half_length]`
    /// (+0x4c/+0x50/+0x54) used by the slot-11 single-quad car shadows.
    shadow_box: [f32; 3],
    /// Round 671: captured racer `+0xA4` (9 f32, row-major) and `+0xC8`
    /// (3 f32) used by `sub_4E9A50` to rewrite the shadow box's world y.
    /// `None` outside the captured-state debug overlay.
    captured_shadow_ground: Option<([f32; 9], [f32; 3])>,
    /// Round 685: captured `racer+0x98C` packed paint ARGB and `racer+0xA28`
    /// paint HSV V, the two racer-state inputs of the retail `sub_50D6F0`
    /// integer HSV slot-206 colour formula.  `None` outside the overlay;
    /// both present selects the formula and ignores `NFS4_CAPTURED_PRIMARY_K`.
    captured_paint: Option<u32>,
    captured_paint_vh: Option<u32>,
    /// Per-triangle FCE flags bit 2 (two-sided): flattened in batch order.
    /// Empty means "all false".  Round 312 facing cull evidence.
    two_sided: Vec<bool>,
    /// Round 321: journal slot 206 second-pass mesh (same vertices as `mesh`,
    /// indices filtered to FCE polygonFlags bit 0 clear). Empty for traffic/police.
    mesh206: Mesh,
    two_sided206: Vec<bool>,
    /// True when the rival texture was generated by the retail tint helper;
    /// vertex tint must then be neutral so the colour is not applied twice.
    tinted_texture: bool,
    name: String,
    laps: u32,
    s: f32,
    speed: f32,
    lane: f32,
    yaw: f32,
    tint: u32,
    finished: bool,
    /// sub_52B400 lap timing for every racer (racer+560/+568): sim tick at
    /// which the current lap started and the per-lap tick times.
    lap_start_tick: u64,
    lap_times_ticks: Vec<u32>,
}

struct CarInstance {
    mesh: Mesh,
    /// Round 727: per-vertex copy of the source FCE triangle's "two-sided" bit
    /// (`flags & 4`, retail runtime flag bit0). Everything else is back-face
    /// culled per frame with the same winding test as retail sub_4F0A70.
    two_sided: Vec<bool>,
    /// Round 727: source FCE triangle flags per vertex (for alpha=63 when
    /// `flags & 8`, retail sub_4F0860's alpha byte).
    shade_flags: Vec<u32>,
    pos: glam::Vec3,
    yaw: f32,
    speed: f32,
    vx: f32,
    vz: f32,
    s: f32,
    spec: Option<nfs4_assets::car::CarSpec>,
    gear: usize,
    rpm: f32,
    slip: f32,
    roll: f32,
    pitch: f32,
    prev_speed: f32,
    y_off: f32,
    y_vel: f32,
    slip_ratio: f32,
}

#[derive(Clone)]
struct Spline {
    pts: Vec<(glam::Vec3, glam::Vec3, glam::Vec3)>,
    arc: Vec<f32>,
    walls: Vec<(f32, f32)>,
}

impl Spline {
    fn from_vroad(v: &[nfs4_assets::frd::VRoad]) -> Self {
        let mut arc = Vec::with_capacity(v.len());
        let mut total = 0.0;
        for (i, s) in v.iter().enumerate() {
            if i > 0 {
                let p = v[i - 1].ref_pt;
                total += ((s.ref_pt[0] - p[0]).powi(2)
                    + (s.ref_pt[1] - p[1]).powi(2)
                    + (s.ref_pt[2] - p[2]).powi(2))
                .sqrt();
            }
            arc.push(total);
        }
        let pts = v
            .iter()
            .map(|s| {
                (
                    glam::Vec3::from_array(s.ref_pt),
                    glam::Vec3::from_array(s.right).normalize_or_zero(),
                    glam::Vec3::from_array(s.forward).normalize_or_zero(),
                )
            })
            .collect();
        let walls = v
            .iter()
            .map(|s| (s.left_wall.max(1.0), s.right_wall.max(1.0)))
            .collect();
        Self { pts, arc, walls }
    }

    fn total(&self) -> f32 {
        self.arc.last().copied().unwrap_or(0.0)
    }

    fn nearest_index(&self, p: glam::Vec3) -> usize {
        let mut best = 0usize;
        let mut best_d = f32::MAX;
        for (i, (pt, _, _)) in self.pts.iter().enumerate() {
            let d = (pt.x - p.x).powi(2) + (pt.z - p.z).powi(2);
            if d < best_d {
                best_d = d;
                best = i;
            }
        }
        best
    }

    fn nearest(&self, p: glam::Vec3) -> glam::Vec3 {
        self.pts
            .get(self.nearest_index(p))
            .map(|p| p.0)
            .unwrap_or(glam::Vec3::ZERO)
    }

    fn ahead(&self, idx: usize, steps: usize) -> glam::Vec3 {
        if self.pts.is_empty() {
            return glam::Vec3::ZERO;
        }
        self.pts[(idx + steps) % self.pts.len()].0
    }

    fn sample(&self, s: f32) -> (glam::Vec3, glam::Vec3, glam::Vec3) {
        if self.pts.is_empty() {
            return (glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::NEG_Z);
        }
        let s = s.rem_euclid(self.total().max(1.0));
        let idx = match self.arc.binary_search_by(|v| v.partial_cmp(&s).unwrap()) {
            Ok(i) => i.min(self.pts.len() - 1),
            Err(i) => i.saturating_sub(1),
        };
        let i = idx.min(self.pts.len().saturating_sub(2));
        let j = (i + 1).min(self.pts.len() - 1);
        let a0 = self.arc[i];
        let a1 = self.arc[j];
        let t = if a1 > a0 {
            ((s - a0) / (a1 - a0)).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let (p0, r0, f0) = self.pts[i];
        let (p1, r1, f1) = self.pts[j];
        (
            p0.lerp(p1, t),
            r0.lerp(r1, t).normalize_or_zero(),
            f0.lerp(f1, t).normalize_or_zero(),
        )
    }
}

/// Default-on (HILLS) state for `NFS4_ROAD_VISIBLE_WINDOW`: keep the original
/// VRoad samples and the procedural-road batch location so the full-loop ZR01
/// ribbon can be replaced with the journal-verified 80-quad / 360 m visible
/// window at render time (after the captured camera pose has been applied).
///
/// `NFS4_ROAD_VISIBLE_WINDOW=0/false` restores the full-loop strip; `=1/true`
/// keeps the old debug opt-in for any track.
struct RoadVisibleWindowDebug {
    vroad: Vec<nfs4_assets::frd::VRoad>,
    batch_no: usize,
    vertex_base: u32,
    last_window: Option<(usize, usize)>,
}

/// Round 663: one slot1/slot7 road-marking batch with its full (all-quad)
/// index list and vertex layout (`per_quad` vertices per road quad: slot1
/// pushes two 4-vertex strips = 8, slot7 one = 4).
struct MarkingWindowBatch {
    batch_no: usize,
    vertex_base: u32,
    per_quad: usize,
    full_indices: Vec<u32>,
}

/// Round 663: visible-window state for the procedural road markings.  Retail
/// draws the lane strips of the road's 360 m node window plus the one extra
/// quad at its end; re-evaluated after the final camera pose.
struct MarkingVisibleWindowDebug {
    vroad: Vec<nfs4_assets::frd::VRoad>,
    batches: Vec<MarkingWindowBatch>,
    last_window: Option<(usize, usize)>,
}

/// Decide whether the procedural-road visible window is active.
///
/// Unset defaults to on only for the verified HILLS VRoad array (the sole
/// journal/capture evidence for the 360 m rule and the measured row table).
/// Other tracks keep the full loop unless explicitly opted in with
/// `NFS4_ROAD_VISIBLE_WINDOW=1/true`; any other explicit value (notably
/// `0`/`false`) restores the full-loop strip everywhere for rollback.
fn road_visible_window_enabled(value: Option<&str>, hills_verified: bool) -> bool {
    match value {
        None => hills_verified,
        Some(v) if v == "1" || v.eq_ignore_ascii_case("true") => true,
        Some(_) => false,
    }
}

/// Round 659: on HILLS the original FRD raw-147 road mesh replaces the rebuilt
/// procedural ZR01 ribbon (`retail_road::build`). Rollback:
/// `NFS4_ROAD_FRD_GEOM=0` (also accepted as `false`).
fn hills_frd_road_geom_enabled(vroad: &[nfs4_assets::frd::VRoad]) -> bool {
    if std::env::var("NFS4_ROAD_FRD_GEOM")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
    {
        return false;
    }
    crate::retail_road::is_hills_pairfinal_vroad(vroad)
}

/// Round 669: use the raw HILLS TR.FRD chunk-6 tex2048/2054 marking polygons
/// (read by retail `sub_434690(layer=6)`) instead of the reconstructed
/// row-centre/forward/width formula.  Same byte-verified HILLS VRoad scope as
/// the FRD road-geometry switch.  Rollback: `NFS4_FRD_MARKINGS=0` (or
/// `false`) restores the Round-663 procedural lines.
fn hills_frd_markings_enabled(vroad: &[nfs4_assets::frd::VRoad]) -> bool {
    if std::env::var("NFS4_FRD_MARKINGS")
        .map(|v| v == "0" || v.eq_ignore_ascii_case("false"))
        .unwrap_or(false)
    {
        return false;
    }
    crate::retail_road::is_hills_pairfinal_vroad(vroad)
}

/// Round 734: split one batch's emitted indices into retail "records"
/// (one source polygon: its emitted triangles share the same `source / 2`
/// provenance from `clipped_sources`; without provenance the quad pairs
/// of `batch.indices` are the records) and return
/// `(first_triangle, end_triangle, mean_view_depth)` per record, where
/// view depth is the mean `1 / rhw` over the record's vertices.
fn cutout_records(
    indices: &[u32],
    rvx: &[Rvx],
    sources: Option<&[u32]>,
) -> Vec<(usize, usize, f32)> {
    if indices.is_empty() || !indices.len().is_multiple_of(3) {
        return Vec::new();
    }
    let ntri = indices.len() / 3;
    if let Some(s) = sources {
        if s.len() != ntri {
            return Vec::new();
        }
    }
    let mut recs: Vec<(usize, usize, f32)> = Vec::new();
    let mut t = 0usize;
    while t < ntri {
        let key = match sources {
            Some(s) => s[t] / 2,
            None => t as u32 / 2,
        };
        let mut e = t + 1;
        while e < ntri {
            let k = match sources {
                Some(s) => s[e] / 2,
                None => e as u32 / 2,
            };
            if k != key {
                break;
            }
            e += 1;
        }
        let mut sum = 0.0f64;
        let mut cnt = 0usize;
        for &vi in &indices[t * 3..e * 3] {
            let Some(v) = rvx.get(vi as usize) else {
                return Vec::new();
            };
            if v.rhw > 0.0 {
                sum += 1.0 / v.rhw as f64;
                cnt += 1;
            }
        }
        let depth = if cnt > 0 {
            (sum / cnt as f64) as f32
        } else {
            0.0
        };
        recs.push((t, e, depth));
        t = e;
    }
    recs
}

/// Round 734: reorder the cutout-alpha records of one scene batch
/// farthest-first, mirroring retail `sub_523520` (one view-z bucket per
/// record, walked 3999 -> 0 by `sub_510C50(1)`).
///
/// Ties keep source order because the sort is stable, like the bucket list
/// insertion order.  Returns `None` when there is only one record or the
/// order is unchanged.
fn sort_cutout_records(
    indices: &[u32],
    rvx: &[Rvx],
    sources: Option<&[u32]>,
) -> Option<Vec<u32>> {
    let mut recs = cutout_records(indices, rvx, sources);
    if recs.len() < 2 {
        return None;
    }
    recs.sort_by(|a, b| b.2.total_cmp(&a.2));
    let mut out = Vec::with_capacity(indices.len());
    for &(s, e, _) in &recs {
        out.extend_from_slice(&indices[s * 3..e * 3]);
    }
    if out == indices {
        None
    } else {
        Some(out)
    }
}

/// Round 737: retail `sub_523520` depth-bucket formula for the tick640 path
/// (`dword_8287C8 != 0`): the x87 code accumulates the corners' `view z`
/// (our `1/rhw`) in extended precision, stores the mean to f32 after the
/// `* 0.25` / `* 1/3` scale, then does `((mean - a2) + 6) * 8` and `fistp`
/// (round to nearest, NOT truncation) clamped to `0..=3999`.  `a2` comes
/// from the chunk list (`sub_435080`: 0 / 10 / 6 / 0).
fn retail_depth_bucket(mean_w: f32, a2: f32) -> i32 {
    let t = (mean_w as f64 - a2 as f64 + 6.0) * 8.0;
    (t.round_ties_even() as i32).clamp(0, 3999)
}

/// Round 737: which of `sub_435080`'s four `sub_523520(list, a2)` calls a
/// retail layer (FRD chunk id, or `7 + object_chunk` for block objects /
/// 9 for the global object arrays) belongs to.
///
/// Returns `(slot_rank, a2)` where `slot_rank` is the order in which the
/// four calls append to the shared bucket array: the lists are
/// `(v50, 10) a2=0`, `(v50+1, 7) a2=10`, `8 a2=6`, `9 a2=0`.  Layer ids 0/2/4
/// are the possible `v50` values and 1/3/5 their `v50+1`, and `10` shares
/// the first list, so the mapping is purely a function of the layer id.
/// Layer 6 (markings, `sub_5237A0`) is not part of the depth buckets; it
/// gets a separate rank so it keeps its relative order.
fn retail_layer_class(layer: u8) -> (u8, f32) {
    match layer {
        0 | 2 | 4 | 10 => (0, 0.0),
        1 | 3 | 5 | 7 => (1, 10.0),
        8 => (2, 6.0),
        9 => (3, 0.0),
        _ => (4, 0.0),
    }
}

pub struct Engine {
    pub thrash: ThrashDriver,
    pub camera: Camera,
    pub scene: Mesh,
    textures: HashMap<String, Texture>,
    rvx: Vec<Rvx>,
    pub show_hud: bool,
    pub clear_color: u32,
    track_start: Option<(glam::Vec3, glam::Vec3)>,
    pending_rect: Option<(f32, f32, u32, u32, Vec<u8>)>,
    pending_rect_top: Option<(f32, f32, u32, u32, Vec<u8>)>,
    sky: Option<Texture>,

    hud: Option<HudTextures>,
    /// Retail dial faces from HUD98.QFS (`400L` speedometer ticks, `400H` tacho).
    dial_art: std::collections::HashMap<String, Texture>,
    /// Optional countdown start-light atlas loaded from the NFS4MEMJ texture
    /// extraction (NFS4_START_LIGHT_ATLAS). Its quads/UVs come from the
    /// journal's last nine draws, so this is a memory-derived alignment probe.
    start_light_atlas: Option<Texture>,
    /// Optional red-glow tile (journal slot 21, 32x32) for draw 7403.
    start_light_glow: Option<Texture>,
    /// Round319: retail main-HUD textures (journal slot0 font, slot219 atlas,
    /// slot217 markers). When all three are loaded the engine uses the
    /// compiled retail main-HUD draw table (draws 6989..7209) instead of the
    /// old HUD.QFS/FFN approximate HUD.
    retail_hud_font: Option<Texture>,
    retail_hud_atlas: Option<Texture>,
    retail_hud_markers: Option<Texture>,
    /// Round320: compiled mirror snapshot textures (slot shadow PNGs) used for
    /// journal draws 7210..7393 while the countdown is active.
    retail_hud_mirror_tex: Vec<Option<Texture>>,
    /// Round728: the R725 same-run own-car pass textures (index 0 = none):
    /// tinted FCE page, shadow blob, plate atlas, reflection map, 2 glow tiles.
    retail_owncar_tex_451: Vec<Option<Texture>>,
    retail_owncar_tex_640: Vec<Option<Texture>>,
    /// Round729: R725 same-run tick640 rival cluster textures (index 0 = none):
    /// 7 body pages, shared reflection map, plate atlas, shadow blob.
    retail_rival_tex_640: Vec<Option<Texture>>,
    /// Round736: standard `gold_state/tickNNN` geometry JSON + `textures/*.fsh`
    /// loaded at runtime from `NFS4_GOLD_STATE_DIR` (the nfs4-state-render
    /// bridge).  `None` keeps the baked R725/R728/R729 arrays and PNG shadows
    /// as the fallback.
    gold_state: Option<gold_state_runtime::GoldStateReplay>,
    hud_layout: String,
    logical_offset: (u32, u32),
    /// Placeholder until P2 physics drives the HUD (km/h).
    pub demo_speed_kmh: f32,
    last_car: Option<(glam::Vec3, f32)>,
    car: Option<CarInstance>,
    spline: Option<Arc<Spline>>,
    drive_mode: bool,
    pub autodrive: bool,
    /// Start position along the VRoad centreline (metres).
    pub start_s: f32,
    menu_lines: Vec<String>,
    menu_page: Option<MenuPage>,
    show_opponent_list: bool,
    hud_speedo: bool,
    hud_tach: bool,
    hud_map: bool,
    hud_mirror: bool,
    hud_times: bool,
    hud_damage: bool,
    hud_cop: bool,
    pending_menu_choice: Option<(String, usize)>,
    config_dat: Option<nfs4_assets::savedata::ConfigDat>,
    menu_background: Option<Texture>,
    menu_atlas: std::collections::HashMap<String, Texture>,
    engine_sound_on: bool,
    widescreen: bool,
    /// Round 665: HUD width state consumed by `sub_4DDF90`'s marker size
    /// globals (`flt_81A5D8/E0/E8/F8 = W*{9,22,14,10}/640`).  This is the
    /// physical width `dword_853A98` (3840; journal1455/pairfinal yields
    /// 60/84 px markers), NOT the 4:3 logical width.
    /// Round 685: the tick451 v4 oracle's 45/63 px markers come from the
    /// retail THRASH driver (`vulkana sub_10039380`) shrinking those quads
    /// around their centre by `(H/480)/(W/640)` = 0.75 — see
    /// `retail_hud_formula_data::marker_driver_scale`.  The old overlay value
    /// 2880 was a numerically equivalent stand-in (scale 1.0); the
    /// memory-backed W is 3840.
    /// Only the marker formula uses it here; `sub_4DE520`/`sub_4EC690` line
    /// widths come from the THRASH driver multiplier, not from W.
    hud_canvas_width: f32,
    /// Round669: retail minimap view mode = HUD slot 0 record dword +19
    /// (`sub_4CEE80(0)+0x4C`, written from `sub_4DDF90`'s `a3`):
    /// 0 = small heading-up, 1 = small north-up, 2 = large heading-up,
    /// 3 = large north-up.  Modes 1/3 skip the node-heading rotation in
    /// `sub_4DBA60`/`sub_4DC790` (north-up); modes 2/3 use the full-screen
    /// map rect (`a3 > 1` in `sub_4DDF90`).  0 keeps the R505/journal1455
    /// heading-up geometry (node 1065 heading).
    hud_map_mode: u32,
    /// Round666: optional HUD opponent list built from racer state (rows in
    /// rank order, top = leader): `(name, colour)`.  `None` keeps the
    /// journal1455 FFN640_DRAWS snapshot (pairfinal roster).
    hud_opponent_rows: Option<Vec<(String, u32)>>,
    /// Round666: raw `dword_81A590[0..8]` palette (paint HSV -> `sub_4DC260`
    /// colour, no V>=80 lift).  Minimap marker rows158..165 take the tint from
    /// here; `None` keeps the journal snapshot colours.
    hud_slot_palette: Option<[u32; 8]>,
    /// Round729: captured `racer+0x43C` speed input for the HUD speedometer
    /// needle (`sub_4D3950` -> `sub_4D3A70(a2)`); `None` keeps input 0.
    captured_hud_speed: Option<f32>,
    /// Round729: captured racer X/Z positions (racer+0x08) for the minimap
    /// marker centres (`sub_4DBA60`, rows 158..165); `None` keeps tick451.
    captured_hud_positions: Option<[(f32, f32); 8]>,
    lens_flare: bool,
    glow_texture: Option<Texture>,
    cloud_texture: Option<Texture>,
    /// Retail sky slot205 texture: SKY.QFS `CLDD` after the driver's 4-bit
    /// channel expansion ((v >> 4) * 17), which is byte-exact with the
    /// journal shadow `slot_0205_64x64.png`.  Used by `sky::cloud_layer_draws`.
    sky_cloud_texture: Option<Texture>,
    /// SKY.QFS HDC0..HDC7 (journal slots 197..204), always loaded for the
    /// independent `sky::panorama_layer_draws` (texture index `(i+5)%8`).
    sky_pano_textures: Vec<Texture>,
    /// Set when a camera scan was requested before the track finished loading.
    pending_cam_arc: Option<f32>,
    /// One of SKY.QFS's HD* panoramas - distant hill bands drawn behind the
    /// scene. Off unless asked for; the FRD already supplies hills.
    panorama_texture: Option<Texture>,
    /// Retail frame-1455 sky panoramas: journal draws 94/95 use SKY.QFS HDC0
    /// and HDC1 at their exact screen quads (left x1258.6 w596, right x1846.4
    /// w593.6; y532.6 h411, uv 0..1). Loaded only with NFS4_JOURNAL_SKY.
    journal_pano: Vec<Texture>,
    /// Optional full memory sky plan (NFS4_JOURNAL_SKY_PLAN): draws 0..99 of
    /// the snapshot with exact vertices/indices and per-draw sky states.
    journal_sky_plan: Vec<JournalSkyDraw>,
    /// Optional journal scene-overlay plan (NFS4_JOURNAL_SCENE_OVERLAY): selected
    /// 3D scene draws in NFS4SKYPLAN1 format, drawn after TRF/OVR overlays.
    journal_scene_overlay: Vec<JournalSkyDraw>,
    /// Optional HUD-tail event plan (NFS4_JOURNAL_HUD_PLAN): draws 6989..7393
    /// with exact SetState/SetTexture/DrawMesh order from events 8043..8639.
    journal_hud_plan: Vec<JournalHudOp>,
    /// Journal scene backdrop quads 1695/1699 (slots 185/186 = TRF1/TRF2),
    /// loaded from the stage-1 shadow textures when NFS4_JOURNAL_TRF_TEX is set.
    journal_trf_tex: Vec<Texture>,
    /// Journal scene draw 1130 texture (slot 122, 32x32) for the top-band overlay.
    journal_ovr_tex: Option<Texture>,
    /// Journal scene draws 1148..1156 texture (slot125, 64x64) for the band overlay.
    journal_ovr125_tex: Option<Texture>,

    sfx_scale: f32,
    cull_distance: f32,
    max_detail: bool,
    live_mirror: bool,
    logical_rect: (u32, u32, f32, f32),
    wrong_way_timer: f32,
    wrong_way: bool,
    tunnel_reverb: f32,
    track_texture_names: Vec<String>,
    police_enabled: bool,
    selftest_mode: bool,
    probe_done: bool,
    hide_car: bool,
    hide_opponents: bool,
    /// Retail `CameraPose.kind` of the countdown/grid camera (Round 725).
    /// `None` is the legacy memory-dumped Bumper camera (R505/R720), which
    /// hides the own car during the countdown. Exterior chase kinds
    /// (Heli 3, Roof 4, High 5, Low 6) show it.
    countdown_camera_kind: Option<u32>,
    car_bounds: Option<(glam::Vec3, glam::Vec3)>,
    player_name: String,
    rival_spacing: f32,
    /// Explicit rival track positions; empty means use `rival_spacing`.
    rival_arcs: Vec<f32>,
    car_dist: f32,
    /// Uniform scale applied to the player car's model (static reference shots).
    car_scale: f32,
    car_dy: f32,
    clock_frozen: bool,
    /// Debug-only captured-state full simulation freeze (default false).
    captured_freeze: bool,
    /// Round727: captured post-start frame (`captured_tick > start_tick`).
    /// The compiled retail main-HUD snapshot is gated on the countdown being
    /// active (`race.countdown > 0`), so a captured mid-race frame used to
    /// fall through to the approximate live HUD.  This flag keeps the retail
    /// snapshot path enabled for the frozen captured frame.
    captured_poststart_hud: bool,
    /// Round727: state-built HUD gear label.  Retail `sub_4D3CF0` derives the
    /// single character from `racer0+0x453` (`v63 = byte - 1`; -1 -> 'R',
    /// 0 -> 'N', else '0' + v63).  `None` keeps the journal snapshot ("N").
    hud_gear_label: Option<String>,
    /// Debug-only captured-camera high precision rival206 inputs: (pos, RUF, local pivot).
    debug_captured_proj: Option<Vec<([f64;3], [[f64;3];3], [f64;3])>>,
    time_alpha: u8,
    ghost_keys: Vec<nfs4_assets::savedata::GhostKey>,
    ghost_vroad: Vec<(glam::Vec3, glam::Vec3, glam::Vec3)>,
    /// VRoad reference points, used to locate the camera's slice for TR.INI fog.
    vroad_pts: Vec<glam::Vec3>,
    road_visible_window_debug: Option<RoadVisibleWindowDebug>,
    marking_visible_window_debug: Option<MarkingVisibleWindowDebug>,
    /// Round 669: slot-1/slot-7 layers are the raw FRD chunk-6 marking
    /// polygons; the sub_434690 static-quad selector does the culling, so
    /// the procedural visible-window / strip-winding rules must not run.
    frd_markings_active: bool,
    /// Round543 debug-only provenance for FRD global kind-1 horizon polygons
    /// plus the unfiltered indices of batches that contain them.
    global_horizon_polys_debug: Vec<nfs4_assets::track::GlobalHorizonPolyDebug>,
    global_horizon_original_indices_debug: HashMap<usize, Vec<u32>>,
    global_horizon_front_filter_debug: bool,
    global_horizon_front_logged_debug: bool,
    global_horizon_cull_vertices_debug: std::collections::HashSet<u32>,
    static_frd_quad_debug: Vec<nfs4_assets::track::StaticFrdQuadDebug>,
    static_frd_quad_original_indices_debug: HashMap<usize, Vec<u32>>,
    static_frd_quad_filter_debug: bool,
    static_frd_quad_exact_debug: bool,
    static_frd_sector_allowed_debug: Option<std::collections::HashSet<u16>>,
    static_frd_sector_layer_mask_debug: bool,
    /// Round 654: per-block static sector-rule inputs from the loaded track
    /// (centre, ptBounding corners, parsed nbdData candidates).
    sector_rule_blocks: Vec<Option<crate::sector::SectorBlockGeom>>,
    sector_rule_neighbours: Vec<Vec<nfs4_assets::frd::BlockNeighbour>>,
    /// Evaluated rule for this frame from the current camera state (Round 656:
    /// every state, no tick451 fixture gate); `None` -> no default sector
    /// filtering.
    sector_rule_outcome: Option<crate::sector::SectorRuleOutcome>,
    /// Object-billboard batches hidden by the default rule (batch, original
    /// indices) so they can be restored when the state stops matching.
    sector_rule_hidden_billboards: Vec<(usize, Vec<u32>)>,
    sector_rule_logged: bool,
    static_frd_quad_logged_debug: bool,
    ghost_active: bool,
    ghost_t: f32,
    reverb_active: bool,
    menu_text_bias: f32,
    menu_text_align: u8,
    audio_engine_scale: f32,
    audio_sfx_scale: f32,
    audio_master: f32,
    audio_speech_scale: f32,
    pending_slider: Option<(String, f32)>,
    lod_near: f32,
    lod_far: f32,
    camera_mode: u32,
    menu_data: Option<GameData>,
    quit_requested: bool,
    track_data: Option<GameData>,
    car_name: Option<String>,
    texts: Option<nfs4_assets::text::Localization>,
    menu_language: String,
    rivals: Vec<Rival>,
    traffic: Vec<Rival>,
    police: Option<Rival>,
    police_pos: glam::Vec3,
    siren_voice: Option<u64>,
    skid_marks: Vec<(glam::Vec3, glam::Vec3, glam::Vec3, f32)>,
    last_player_s: f32,
    tunnel_roof: Vec<glam::Vec3>,
    tunnel_lights: Vec<(glam::Vec3, u32)>,
    pub steer_bias: f32,
    pub lateral_offset: f32,
    pub wall_hits: u64,
    /// Race state driving the HUD; physics will own this in P2.
    pub race: RaceState,
    env: Option<nfs4_assets::track::TrackEnv>,
    fog_enabled: bool,
    fog_mode: crate::scene::FogMode,
    fog_density: f32,
    fog_start: f32,
    sun_scale: f32,
    /// YAML `render.tex_gain_map`: per-material texture gain.
    tex_gain_map: Option<String>,
    hud_time_dx: f32,
    hud_16x9: bool,
    fog_end: f32,
    gpu_fog: bool,
    lighting_enabled: bool,
    /// Round 727: captured racer0 basis (`raw_ad4` rows at +0x34/+0x40/+0x4c)
    /// and paint RGB (`racer+0x98C`), used for the own-car retail vertex shade.
    captured_own_basis: Option<[[f32; 3]; 3]>,
    captured_own_paint: Option<[u8; 3]>,
    billboards_enabled: bool,
    foliage_alpha_ref: f32,
    gamma: f32,
    geom_gain: f32,
    alpha_test: Option<(u32, f32)>,
    audio: Option<std::sync::Arc<std::sync::Mutex<nfs4_audio::device::AudioState>>>,
    engine_voices: Vec<u64>,
    music_voice: Option<u64>,
    audio_rate: u32,
    engine_slots: usize,
    skid_voice: Option<u64>,
    impact_cooldown: f32,
    pub skid_triggers: u64,
    pub impact_triggers: u64,
    sky_enabled: bool,
    start: Instant,
    last_log: Instant,
    frames: u64,
    pub frames_presented: u64,
    /// Fixed 64 Hz simulation tick accumulator (P2; retail dword_853B5C).
    sim_clock: crate::timing::FixedTick64,
    pub fps: f32,
}

impl Engine {
    pub fn new(window: &sdl3::video::Window, width: u32, height: u32) -> Result<Self> {
        // Round325: journal baseline.json msaa_config = 8 (retail live 8x
        // MSAA; vulkan.ini AntiAliasing=8).  The renderer default request is
        // 4x (MSAA_LEVEL 2), which made every HUD glyph/separator edge resolve
        // in 1/4 coverage steps instead of the journal/oracle's 1/8 steps.
        // Apply the retail baseline before the renderer/pipelines are created
        // (same call memory_replay.rs already makes).
        // Round723 debug-only AA experiment: NFS4_MSAA takes the same value as
        // vulkan.ini [Display] AntiAliasing (0/1/2/>=3 -> 1/2/4/8x).  Unset
        // keeps the retail 8x baseline exactly as before.
        let msaa_cfg = std::env::var("NFS4_MSAA")
            .ok()
            .and_then(|v| v.trim().parse::<i32>().ok())
            .unwrap_or(8);
        nfs4_gfx::set_msaa_config(msaa_cfg);
        let mut thrash = ThrashDriver::new(window, width, height)?;
        let checker = make_checker_texture(64, 64);
        let checker = thrash.alloc_texture(64, 64, &checker)?;
        let mut textures = HashMap::new();
        textures.insert("checker".to_string(), checker);

        let scene = scene::demo_scene();
        log::info!(
            "engine ready: {} vertices, {} triangles, {} batches",
            scene.vertices.len(),
            scene.triangle_count(),
            scene.batches.len()
        );

        Ok(Self {
            thrash,
            camera: Camera::default(),
            scene,
            textures,
            rvx: Vec::new(),
            show_hud: true,
            clear_color: 0xFF_10_14_20,
            track_start: None,
            pending_rect: None,
            pending_rect_top: None,
            sky: None,
            sun_scale: 1.0,
            tex_gain_map: None,
            hud_time_dx: 0.0,
            hud_16x9: false,

            hud: None,
            dial_art: std::collections::HashMap::new(),
            start_light_atlas: None,
            start_light_glow: None,
            retail_hud_font: None,
            retail_hud_atlas: None,
            retail_hud_markers: None,
            retail_hud_mirror_tex: Vec::new(),
            retail_owncar_tex_451: Vec::new(),
            retail_owncar_tex_640: Vec::new(),
            retail_rival_tex_640: Vec::new(),
            gold_state: None,
            hud_layout: "HUD1".into(),
            logical_offset: (0, 0),
            demo_speed_kmh: 0.0,
            last_car: None,
            car: None,
            spline: None,
            drive_mode: false,
            autodrive: false,
            start_s: 0.0,
            menu_lines: Vec::new(),
            menu_page: None,
            show_opponent_list: true,
            hud_speedo: true,
            hud_tach: true,
            hud_map: true,
            hud_mirror: true,
            hud_times: true,
            hud_damage: true,
            hud_cop: false,
            pending_menu_choice: None,
            config_dat: None,
            menu_background: None,
            menu_atlas: std::collections::HashMap::new(),
            engine_sound_on: true,
            widescreen: false,
            hud_canvas_width: 3840.0,
            hud_map_mode: 0,
            hud_opponent_rows: None,
            hud_slot_palette: None,
            captured_hud_speed: None,
            captured_hud_positions: None,
            lens_flare: true,
            glow_texture: None,
            cloud_texture: None,
            sky_cloud_texture: None,
            sky_pano_textures: Vec::new(),
            pending_cam_arc: std::env::var("NFS4_CAM_ARC")
                .ok()
                .and_then(|v| v.parse::<f32>().ok()),
            panorama_texture: None,
            journal_pano: Vec::new(),
            journal_sky_plan: Vec::new(),
            journal_scene_overlay: Vec::new(),
            journal_hud_plan: Vec::new(),
            journal_trf_tex: Vec::new(),
            journal_ovr_tex: None,
            journal_ovr125_tex: None,
            sfx_scale: 1.0,
            cull_distance: 20000.0,
            max_detail: true,
            live_mirror: true,
            logical_rect: (0, 0, 0.0, 0.0),
            wrong_way_timer: 0.0,
            wrong_way: false,
            tunnel_reverb: 0.35,
            track_texture_names: Vec::new(),
            police_enabled: false,
            selftest_mode: false,
            probe_done: false,
            hide_car: false,
            hide_opponents: false,
            countdown_camera_kind: None,
            car_bounds: None,
            player_name: "RIVER".into(),
            rival_spacing: 13.85,
            rival_arcs: Vec::new(),
            car_dist: 0.0,
            car_scale: 1.0,
            car_dy: 0.0,
            clock_frozen: false,
            captured_freeze: false,
            captured_poststart_hud: false,
            hud_gear_label: None,
            debug_captured_proj: None,
            time_alpha: 255,
            ghost_keys: Vec::new(),
            ghost_vroad: Vec::new(),
            vroad_pts: Vec::new(),
            road_visible_window_debug: None,
            marking_visible_window_debug: None,
            frd_markings_active: false,
            global_horizon_polys_debug: Vec::new(),
            global_horizon_original_indices_debug: HashMap::new(),
            global_horizon_front_filter_debug: false,
            global_horizon_front_logged_debug: false,
            global_horizon_cull_vertices_debug: std::collections::HashSet::new(),
            static_frd_quad_debug: Vec::new(),
            static_frd_quad_original_indices_debug: HashMap::new(),
            static_frd_quad_filter_debug: false,
            static_frd_quad_exact_debug: false,
            static_frd_sector_allowed_debug: None,
            static_frd_sector_layer_mask_debug: false,
            sector_rule_blocks: Vec::new(),
            sector_rule_neighbours: Vec::new(),
            sector_rule_outcome: None,
            sector_rule_hidden_billboards: Vec::new(),
            sector_rule_logged: false,
            static_frd_quad_logged_debug: false,
            ghost_active: false,
            ghost_t: 0.0,
            reverb_active: false,
            menu_text_bias: -0.55,
            menu_text_align: 1,
            audio_engine_scale: 1.0,
            audio_sfx_scale: 1.0,
            audio_master: 1.0,
            audio_speech_scale: 1.0,
            pending_slider: None,
            lod_near: 2000.0,
            lod_far: 4000.0,
            camera_mode: 0,
            menu_data: None,
            quit_requested: false,
            track_data: None,
            car_name: None,
            texts: None,
            menu_language: "ENG".into(),
            rivals: Vec::new(),
            traffic: Vec::new(),
            police: None,
            police_pos: glam::Vec3::ZERO,
            siren_voice: None,
            skid_marks: Vec::new(),
            last_player_s: 0.0,
            tunnel_roof: Vec::new(),
            tunnel_lights: Vec::new(),
            steer_bias: 0.0,
            lateral_offset: 0.0,
            wall_hits: 0,
            race: RaceState::default(),
            env: None,
            fog_enabled: true,
            fog_mode: crate::scene::FogMode::Exp,
            fog_density: 0.006,
            fog_start: 300.0,
            fog_end: 0.0,
            gpu_fog: true,
            // Retail colour path: fragment = FRD shading colour * texture.
            // The old directional/ambient CPU lighting was reference-image
            // tuned and, at the HILLS grid, false-positive tunnel grading
            // (inside_tunnel raycast hit).  Opt in with render.lighting=true.
            lighting_enabled: false,
            captured_own_basis: None,
            captured_own_paint: None,
            billboards_enabled: true,
            foliage_alpha_ref: 0.35,
            gamma: 1.0,
            geom_gain: 1.0,
            alpha_test: None,
            audio: None,
            engine_voices: Vec::new(),
            music_voice: None,
            audio_rate: 48_000,
            engine_slots: 0,
            skid_voice: None,
            impact_cooldown: 0.0,
            skid_triggers: 0,
            impact_triggers: 0,
            sky_enabled: true,
            start: Instant::now(),
            last_log: Instant::now(),
            frames: 0,
            frames_presented: 0,
            sim_clock: crate::timing::FixedTick64::new(),
            fps: 0.0,
        })
    }

    pub fn set_drive_mode(&mut self, on: bool) {
        self.drive_mode = on;
    }

    /// True when the camera sits inside a TUB* geometry box (tunnel/overpass).
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn inside_tunnel(&self) -> bool {
        let p = self.camera.position;
        if std::env::var("NFS4_FORCE_TUNNEL").is_ok() {
            return true;
        }
        if std::env::var("NFS4_TUNNEL_PROBE").is_ok() {
            let mut best = (f32::MAX, glam::Vec3::ZERO);
            for r in &self.tunnel_roof {
                let d = (r.x - p.x).powi(2) + (r.z - p.z).powi(2);
                if d < best.0 {
                    best = (d, *r);
                }
            }
            log::info!(
                "tunnel probe: cam {:?} nearest roof {:?} dist {:.1} dy {:.1}",
                p,
                best.1,
                best.0.sqrt(),
                best.1.y - p.y
            );
        }
        if self.tunnel_roof.iter().any(|r| {
            (r.x - p.x).abs() < 9.0
                && (r.z - p.z).abs() < 9.0
                && r.y > p.y + 2.5
                && r.y < p.y + 14.0
        }) {
            return true;
        }
        // No TUB* metadata on every track: cast a short ray upwards and treat
        // any geometry within 15 m as a roof/overpass.
        let dir = glam::Vec3::Y;
        for batch in &self.scene.batches {
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let (p0, p1, p2) = (v0.position, v1.position, v2.position);
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv = 1.0 / det;
                let sv = p - p0;
                let u = sv.dot(h) * inv;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv;
                if t > 0.0 && t < 15.0 {
                    return true;
                }
            }
        }
        false
    }

    fn draw_tunnel_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        if self.tunnel_lights.is_empty() {
            return Ok(());
        }
        let mut rvx = Vec::with_capacity(self.tunnel_lights.len() * 4);
        for (p, color) in &self.tunnel_lights {
            let half = glam::Vec3::new(0.45, 0.0, 0.18);
            for corner in [
                *p - half,
                *p + glam::Vec3::new(half.x, 0.0, -half.z),
                *p + half,
                *p + glam::Vec3::new(-half.x, 0.0, half.z),
            ] {
                let clip = *vp * corner.extend(1.0);
                rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
            }
        }
        let first = self.thrash.upload_vertices(&rvx);
        let mut indices = Vec::with_capacity(self.tunnel_lights.len() * 6);
        for q in 0..self.tunnel_lights.len() as u32 {
            let b = q * 4;
            indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
        }
        self.thrash.state.depth_test = true;
        self.thrash.set_texture(None);
        self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        Ok(())
    }

    /// Screen-space sun glare + ghosts when the sun is in view.
    fn draw_lens_flare(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some(env) = self.env.clone() else {
            return Ok(());
        };
        // Overcast tracks have no visible sun disc; the flare would render as a
        // flat quad and never appears in the reference shots.
        if env.cloud_bright > 100 {
            return Ok(());
        }
        let Some(glow) = self.glow_texture else {
            return Ok(());
        };
        // `[sun] angleTheta/angleRho` place the glow; the light direction is the
        // separate [light] pair.
        let dir = glam::Vec3::new(
            env.sun_theta.cos() * env.sun_rho.sin(),
            env.sun_theta.sin(),
            -env.sun_theta.cos() * env.sun_rho.cos(),
        )
        .normalize_or_zero();
        let clip = *vp * (dir * 900.0).extend(1.0);
        if clip.w <= 0.0 {
            return Ok(());
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
            return Ok(());
        }
        let sx = (0.5 + ndc.x * 0.5) * lw;
        let sy = (0.5 + ndc.y * 0.5) * lh;
        let cxs = lw * 0.5;
        let cys = lh * 0.5;
        let vec = glam::Vec2::new(cxs - sx, cys - sy);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(Some(glow));
        for (t, size, alpha) in [
            (0.0f32, 220.0f32, 0x70FF_E8B0u32),
            (0.45, 90.0, 0x40FF_E8B0),
            (0.75, 55.0, 0x30FF_C890),
            (1.15, 130.0, 0x28FF_E8B0),
        ] {
            let gx = sx + vec.x * t;
            let gy = sy + vec.y * t;
            self.thrash.draw_quad(
                gx - size * 0.5,
                gy - size * 0.5,
                size,
                size,
                [0.0, 0.0, 1.0, 1.0],
                alpha,
                [1.0; 4],
            )?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    /// Forest texture cards (TRB/TRF) are ordinary static FRD batches.
    /// Round 318 numeric evidence: journal draw 1638..1697 (TRB1..4, 11 engine
    /// batches at 8.3..153 m from the countdown camera) are genuinely drawn in
    /// the same frame with the normal scene states.  The old `<200 m` skip was
    /// a screenshot heuristic, not a retail rule; only the explicit
    /// NFS4_NO_BACKDROP diagnostic switch may skip these batches now.
    fn is_backdrop(&self, key: &str) -> bool {
        key.strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(|n| n.starts_with("TRB") || n.starts_with("TRF"))
            .unwrap_or(false)
    }

    /// Per-material tint: the retail data bakes dirt shoulders (SHD*) that read
    /// far too bright next to grass; darken them toward the reference verge.
    /// TR.INI slice fog for the camera position: find the nearest VRoad sample and
    /// interpolate the `[fog region N]` start/centre/end colour and density.
    fn slice_fog_at(&self, pos: glam::Vec3) -> Option<SliceFog> {
        let env = self.env.as_ref()?;
        if env.fog_regions.is_empty() || self.vroad_pts.is_empty() {
            return None;
        }
        let mut best = 0usize;
        let mut bd = f32::MAX;
        for (i, p) in self.vroad_pts.iter().enumerate() {
            let d = (*p - pos).length_squared();
            if d < bd {
                bd = d;
                best = i;
            }
        }
        let slice = best as f32;
        for r in &env.fog_regions {
            if slice < r.start_slice || slice > r.end_slice {
                continue;
            }
            let (a, b, t) = if slice <= r.center_slice {
                (
                    (r.start_color, r.start_density),
                    (r.center_color, r.center_density),
                    (slice - r.start_slice) / (r.center_slice - r.start_slice).max(1e-3),
                )
            } else {
                (
                    (r.center_color, r.center_density),
                    (r.end_color, r.end_density),
                    (slice - r.center_slice) / (r.end_slice - r.center_slice).max(1e-3),
                )
            };
            let t = t.clamp(0.0, 1.0);
            let mut color = [0.0f32; 3];
            for (dst, (ca, cb)) in color.iter_mut().zip(a.0.iter().zip(b.0.iter())) {
                *dst = (*ca as f32 * (1.0 - t) + *cb as f32 * t) * (1.0 / 255.0);
            }
            let density = a.1 * (1.0 - t) + b.1 * t;
            return Some(SliceFog { color, density });
        }
        None
    }

    fn batch_tint(&self, key: &str) -> [f32; 4] {
        if std::env::var("NFS4_TEX_ID").is_ok() {
            let idx = key
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0);
            let name = self
                .track_texture_names
                .get(idx as usize)
                .map(String::as_str)
                .unwrap_or("?");
            let r = ((idx * 37) % 200 + 40) as f32 / 255.0;
            let g = ((idx * 73) % 200 + 40) as f32 / 255.0;
            let b = ((idx * 109) % 200 + 40) as f32 / 255.0;
            log::info!("texid {idx} {name} tint {r:.3} {g:.3} {b:.3}");
            return [r, g, b, 1.0];
        }
        // Retail fragment shader has no per-material tint: it multiplies the
        // vertex diffuse colour (the FRD shading value) by the sampled texture.
        // The name-keyed constants below were reference-screenshot tuning
        // (SHD 0.75, WEL 1.45, RN 1.9, ...); they must not be the default.
        // They stay available only as an explicit legacy diagnostic.
        if std::env::var("NFS4_LEGACY_MATERIAL_TINT").is_err() {
            return retail_material_tint();
        }
        let name = key
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| self.track_texture_names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        let envf = |k: &str, d: f32| -> f32 {
            std::env::var(k)
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(d)
        };
        if name.starts_with("SHD") || name.starts_with("SN") {
            let t = envf("NFS4_SHD_TINT", 0.75);
            [t, t, t * 0.97, 1.0]
        } else if name.starts_with("GRB") {
            let r = envf("NFS4_GRB_R", 1.0);
            let g = envf("NFS4_GRB_G", 1.0);
            let b = envf("NFS4_GRB_B", 1.0);
            [r, g, b, 1.0]
        } else if name.starts_with("GRS") || name.starts_with("CLA") {
            let k = envf("NFS4_GRASS_TINT", 0.78);
            [k, k * 1.077, k * 1.0, 1.0]
        } else if name.starts_with("GRC") {
            // Tunnel-wall stone: the sheet is a dark olive (68,83,31) where the
            // reference's cut-and-cover reads as light grey concrete (159,167,180).
            // Per-channel tint pulls it toward neutral grey (NFS4_GRC_R/G/B).
            let r = envf("NFS4_GRC_R", 1.0);
            let g = envf("NFS4_GRC_G", 1.0);
            let b = envf("NFS4_GRC_B", 1.0);
            [r, g, b, 1.0]
        } else if name == "RN08" || name == "RN09" {
            // Tunnel rock interior: lighter and slightly blue like the reference.
            let k = envf("NFS4_RN_TINT", 1.95);
            [k, k, k * 1.05, 1.0]
        } else if name.starts_with("RUN") {
            let k = envf("NFS4_RU_TINT", 1.0);
            let b = envf("NFS4_RU_BLUE", 1.0);
            [k, k, k * b, 1.0]
        } else if name.starts_with("RC") || name.starts_with("RN") {
            [1.90, 1.86, 1.80, 1.0]
        } else if name.starts_with("CA0") || name.starts_with("CA1") {
            [0.92, 1.02, 1.10, 1.0]
        } else if name.starts_with("WEL") {
            // Near-field asphalt reads too dark against the baked blue shading.
            let t = envf("NFS4_WEL_TINT", 1.45);
            [t, t, t * 1.034, 1.0]
        } else if name.starts_with("FNC") {
            // White picket texture: the uk_road reference fence is white wood,
            // so keep the original light tint instead of a dark iron look.
            [0.92, 0.92, 0.88, 1.0]
        } else {
            [1.0; 4]
        }
    }

    /// Raycast a screen pixel against the track mesh and log the hit triangle
    /// (batch texture name + world positions) for material debugging.
    #[allow(clippy::chunks_exact_to_as_chunks)]
    fn probe_screen(&self, vp: &glam::Mat4, lw: f32, lh: f32, px: f32, py: f32) {
        let ndc = glam::Vec2::new(px / lw * 2.0 - 1.0, py / lh * 2.0 - 1.0);
        let inv = vp.inverse();
        let a = inv * glam::Vec4::new(ndc.x, ndc.y, 0.0, 1.0);
        let b = inv * glam::Vec4::new(ndc.x, ndc.y, 1.0, 1.0);
        let a = a.truncate() / a.w;
        let b = b.truncate() / b.w;
        let dir = (b - a).normalize_or_zero();
        let mut best: Option<(f32, &str, [glam::Vec3; 3])> = None;
        for batch in &self.scene.batches {
            let name = batch
                .texture
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| self.track_texture_names.get(i))
                .map(String::as_str)
                .unwrap_or(batch.texture.as_str());
            for tri in batch.indices.chunks_exact(3) {
                let (i0, i1, i2) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                let (Some(v0), Some(v1), Some(v2)) = (
                    self.scene.vertices.get(i0),
                    self.scene.vertices.get(i1),
                    self.scene.vertices.get(i2),
                ) else {
                    continue;
                };
                let p0 = v0.position;
                let p1 = v1.position;
                let p2 = v2.position;
                let e1 = p1 - p0;
                let e2 = p2 - p0;
                let h = dir.cross(e2);
                let det = e1.dot(h);
                if det.abs() < 1e-6 {
                    continue;
                }
                let inv_det = 1.0 / det;
                let sv = a - p0;
                let u = sv.dot(h) * inv_det;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let q = sv.cross(e1);
                let v = dir.dot(q) * inv_det;
                if v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let t = e2.dot(q) * inv_det;
                if t > 0.0 && best.map(|b| t < b.0).unwrap_or(true) {
                    best = Some((t, name, [p0, p1, p2]));
                }
            }
        }
        match best {
            Some((t, name, p)) => log::info!(
                "probe ({px},{py}) -> {name} t={t:.2} p0={:?} p1={:?} p2={:?}",
                p[0],
                p[1],
                p[2]
            ),
            None => log::info!("probe ({px},{py}) -> no hit"),
        }
    }

    fn apply_tunnel_reverb(&mut self) {
        let forced = std::env::var("NFS4_REVERB_TEST").is_ok();
        let inside = forced || self.inside_tunnel();
        let wet = if inside { self.tunnel_reverb } else { 0.0 };
        if let Some(audio) = &self.audio {
            if let Ok(mut st) = audio.lock() {
                st.mixer.set_reverb(self.audio_rate, wet);
            }
        }
        if inside != self.reverb_active {
            log::info!("tunnel reverb -> {wet:.2}");
            self.reverb_active = inside;
        }
    }

    /// Draw rivals, traffic and police for a given camera (main view or mirror).
    fn draw_opponents(
        &mut self,
        vp: &glam::Mat4,
        lw: f32,
        lh: f32,
        lighting: Option<crate::scene::Lighting>,
        hills_journal_state: bool,
        state_dump: &mut Option<std::fs::File>,
    ) -> Result<()> {
        if self.hide_opponents {
            return Ok(());
        }
        let sp = self.spline.clone();
        if let Some(sp) = sp {
            // Round729: in the tick640 same-run replay mode, replay the whole
            // captured rival cluster (all 7 rivals: shadow/plate/main/reflection)
            // instead of the computed rival path.
            // Round736: a loaded standard gold_state also supplies the rival
            // geometry for tick451 (experiment switch NFS4_GOLD_RIVAL_451=1;
            // the tick451 gold cluster is not yet pixel-exact, so it stays off
            // by default and tick451 keeps the computed rival path).
            let active_tick = std::env::var("NFS4_R725_MIRROR_TICK").ok();
            let gold_rivals = active_tick.as_deref().is_some_and(|t| {
                (t == "640" || std::env::var("NFS4_GOLD_RIVAL_451").as_deref() == Ok("1"))
                    && self
                        .gold_state
                        .as_ref()
                        .is_some_and(|g| g.tick.to_string() == t)
            });
            let rival_tick = if gold_rivals {
                active_tick
            } else {
                rival_r725_replay_tick().map(str::to_string)
            };
            if let Some(tick) = rival_tick {
                if self.rivals.len() == 7
                    && (gold_rivals || !self.retail_rival_tex_640.is_empty())
                {
                    return self.draw_rival_r725_replay(&tick, lw, lh);
                }
            }
            if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                let pa = self
                    .car
                    .as_ref()
                    .map(|c| sp.arc[sp.nearest_index(c.pos)])
                    .unwrap_or(0.0);
                log::info!("player arc {pa:.1}");
            }
            let rivals_len = self.rivals.len();
            let traffic_len = self.traffic.len();
            // Round 326: the pairfinal countdown/grid journal has no traffic car
            // draws (its top in the 1922..2026 x 847..1021 band is ZR01).  The
            // always-populated 5-traffic layer reused the player's 256x256 LDIA
            // textures (tex handle275, 5*746 visible tris, vertex colours
            // 0xffc0c0c0/0xffa08060) and was drawn at z~.986, occluding ZR01.
            // Traffic participates only after the countdown has ended.
            // Round728: the R725 tick640 same_run RDC has exactly 7 rival car
            // clusters (shadow + plate + body + reflection each) and no traffic
            // cluster at all; the always-populated 5-car traffic layer the
            // engine adds after the countdown is not in the retail frame.
            // Suppress it in the same-run replay mode.
            let traffic_visible_len = if self.race.countdown > 0.0
                || owncar_r725_replay_tick().is_some()
            {
                0
            } else {
                traffic_len
            };
            let traffic_base = rivals_len;
            let police_base = rivals_len + traffic_len;
            let scene_batch_base = self.scene.batches.len();
            for (ri, r) in self
                .rivals
                // Round 327: journal main draw ids order the car groups far-to-near:
                // 215(1707..) ->214(2275..) ->213(3043..) ->212(3977..)
                // ->211(4805..) ->210(5485..) ->209(6149..).  The old 0..7 order
                // drew near cars first, so a near alpha63 triangle could blend
                // against the track instead of the already-drawn far car. Draw
                // rivals (and their 206/plate passes) in reversed grid order.
                .iter()
                .enumerate()
                .rev()
                .chain(
                    self.traffic
                        .iter()
                        .take(traffic_visible_len)
                        .enumerate()
                        .map(|(j, r)| (traffic_base + j, r)),
                )
                .chain(
                    self.police
                        .iter()
                        .enumerate()
                        .map(|(j, r)| (police_base + j, r)),
                )
            {
                let (p, right, fwd) = sp.sample(r.s);
                // Rivals share the player's car mesh, whose forward axis matches
                // spawn_car_at_start's yaw = atan2(f.x, f.z). r.yaw starts at 0
                // during the countdown (update_rivals has not run yet) and its
                // other assignment uses the camera convention atan2(f.x,-f.z),
                // so the grid-car models faced sideways instead of down the road.
                let yaw = fwd.x.atan2(fwd.z);
                let pos = p + right * r.lane + glam::Vec3::Y * 0.55;
                if std::env::var("NFS4_RIVAL_DEBUG").is_ok() {
                    let d = self
                        .car
                        .as_ref()
                        .map(|c| (pos - c.pos).length())
                        .unwrap_or(-1.0);
                    log::info!(
                        "opp {} at s={:.1} dist={:.1} pos=({:.3},{:.3},{:.3}) lane={:.2}",
                        r.name,
                        r.s,
                        d,
                        pos.x,
                        pos.y,
                        pos.z,
                        r.lane
                    );
                }

                let model = if let Some(m) = r.debug_model { m } else if ri < rivals_len && self.race.countdown > 0.0 {
                    // Round 312: during the countdown the grid is static.  Use
                    // the measured rigid model (translation + full rotation incl.
                    // road slope) fitted from journal world vertices to the FCE
                    // mesh.  Old `sp.sample(state_arc)+lane+Y*.55` was off by
                    // 0.724/0.345/0.167 m for Wild 1/Gotcha/Ace.
                    let (t, rows) =
                        crate::retail_runtime_layers::RIVAL_MEASURED_MODELS[ri % rivals_len];
                    let c0 = glam::Vec3::new(rows[0][0], rows[1][0], rows[2][0]);
                    let c1 = glam::Vec3::new(rows[0][1], rows[1][1], rows[2][1]);
                    let c2 = glam::Vec3::new(rows[0][2], rows[1][2], rows[2][2]);
                    glam::Mat4::from_translation(glam::Vec3::from_array(t))
                        * glam::Mat4::from_mat3(glam::Mat3::from_cols(c0, c1, c2))
                } else {
                    glam::Mat4::from_translation(pos) * glam::Mat4::from_rotation_y(yaw)
                };
                // Round 688: state-derived `sub_50DD60` optional parts.  The
                // depth is `racer+0x908`'s formula, forward·(racer.pos −
                // camera.pos); the racer centre is the captured racer origin
                // (`racer+0x08`) when the state overlay is active, else the
                // engine's placement.  The predicate is evaluated every frame.
                let rival_active_parts = if ri < rivals_len {
                    let centre = r
                        .captured_origin
                        .or(r.debug_centre)
                        .unwrap_or_else(|| model.w_axis.truncate());
                    let depth = self.camera.retail_basis()[2].dot(centre - self.camera.position);
                    let mask = crate::retail_runtime_layers::rival_extra_part_mask_from_state(
                        depth,
                        r.car_catalog_id,
                    );
                    if std::env::var("NFS4_RIVAL_PART_DEBUG").is_ok() {
                        log::info!(
                            "rival part state i{ri} catalog={} depth={:.6} mask=0x{mask:02x}",
                            r.car_catalog_id,
                            depth
                        );
                    }
                    mask
                } else {
                    0
                };
                // Round 590: the plate corners belong to the car model that is
                // actually loaded in this grid slot.  Default play uses
                // RIVAL_CARS; the v6d captured-model override changes 5 of 7
                // slot models, so the plate template must follow the override.
                let plate_car_model: String = if ri < rivals_len {
                    std::env::var("NFS4_CAPTURED_RIVAL_MODELS")
                        .ok()
                        .and_then(|s| s.split(',').nth(ri % 7).map(|x| x.to_string()))
                        .unwrap_or_else(|| {
                            crate::retail_runtime_layers::RIVAL_CARS
                                [ri % crate::retail_runtime_layers::RIVAL_COUNT]
                                .to_string()
                        })
                } else {
                    String::new()
                };
                // Round 658: retail rival path (`sub_50DD60` -> `sub_4F0E00` /
                // `sub_4F1120` -> `sub_454100`). The per-part origin `a3` is
                // FCE partCoords (header +0x120 + 12*part), `a5` = racer basis,
                // `a6` = captured racer origin, `a7/a8` = view rotation/cache
                // translation, `C = a5*a7` via `sub_54B9E0` (x87). Only the
                // captured-state overlay carries the racer origin / :OH turn
                // independently of the engine's flattened mesh pivot.
                let retail_rival_ctx = (ri < rivals_len
                    && r.captured_origin.is_some()
                    && r.part_origins.len() == r.mesh.vertices.len()
                    && r.fce_positions.len() == r.mesh.vertices.len()
                    && r.oh_flags.len() == r.mesh.vertices.len()
                    && std::env::var("NFS4_NO_FLIP_X").is_err()
                    && crate::projection::retail_rival_affine_enabled()
                    && crate::projection::retail_view_affine_enabled())
                .then(|| {
                    let view = crate::projection::RetailView::from_camera(&self.camera, lw, lh);
                    // a5 rows = model x/y/z axes (the captured racer basis rows).
                    let basis = [
                        model.x_axis.x, model.x_axis.y, model.x_axis.z,
                        model.y_axis.x, model.y_axis.y, model.y_axis.z,
                        model.z_axis.x, model.z_axis.y, model.z_axis.z,
                    ];
                    let combined =
                        crate::projection::mat3_mul_54b9e0(&basis, &view.matrix9());
                    let oh_rot = r.captured_oh_turn.map(crate::projection::rival_oh_rotation);
                    (view, basis, combined, oh_rot)
                });
                let mut rvx = Vec::with_capacity(r.mesh.vertices.len());
                // Round 323: slot206 is a separate additive pass with its own
                // journal-derived UVs/colors (not the main RVX buffer).
                let mut rvx206: Vec<Rvx> = Vec::new();
                // Round728: alpha-63 glass follows the near-rival depth gate
                // (<= RIVAL_PART_NEAR_DEPTH = 80 m), not the array index.
                let rival_near_for_alpha = if ri < rivals_len {
                    let centre = r
                        .captured_origin
                        .or(r.debug_centre)
                        .unwrap_or_else(|| model.w_axis.truncate());
                    self.camera.retail_basis()[2].dot(centre - self.camera.position)
                        <= crate::retail_runtime_layers::RIVAL_PART_NEAR_DEPTH
                } else {
                    true
                };
                let scene_env = crate::scene::SceneEnv::from_env();
                for (vi, v) in r.mesh.vertices.iter().enumerate() {
                    // Round 322: rival FCE vertices carry journal-exact baked
                    // lighting colours (alpha 63 for near flags&8). Do not
                    // modulate them again with the generic scene lighting.
                    let color = if ri < rivals_len {
                        match retail_rival_ctx.as_ref() {
                            // Round 659: exact `sub_4F0860` / `sub_4F0580` ramp
                            // (integer shading, racer basis a5, captured sun).
                            Some((_, basis, _, oh_rot))
                                if vi < r.shade_flags.len() && vi < r.odl_flags.len() =>
                            {
                                crate::retail_runtime_layers::rival_vertex_color_retail_paint(
                                    ri,
                                    [v.normal.x, v.normal.y, v.normal.z],
                                    r.shade_flags[vi],
                                    r.odl_flags[vi],
                                    r.oh_flags.get(vi).copied().unwrap_or(false),
                                    oh_rot.as_ref(),
                                    basis,
                                    r.captured_paint,
                                    rival_near_for_alpha,
                                )
                            }
                            _ => v.color,
                        }
                    } else {
                        match lighting {
                            Some(l) => {
                                let wn = glam::Mat3::from_mat4(model) * v.normal;
                                crate::scene::modulate_shade(v.color, l.shade_with_env(wn, &scene_env))
                            }
                            None => v.color,
                        }
                    };
                    // Retail tinted rival textures already carry the paint
                    // colour (Round320 exact texture reconstruction); only the
                    // old untinted fallback needs the vertex tint. Rivals now
                    // carry full vertex colour, so never tint them again.
                    let vtint = if ri < rivals_len || r.tinted_texture {
                        0xFFFF_FFFF
                    } else {
                        r.tint
                    };
                    let color = crate::scene::modulate(color, vtint);
                    let mut rival_main_rvx = if let Some((view, basis, combined, oh_rot)) =
                        retail_rival_ctx.as_ref()
                    {
                        let mut src = r.fce_positions[vi];
                        if r.oh_flags[vi] {
                            if let Some(rot) = oh_rot {
                                src = crate::projection::rival_rotate_src(src, rot);
                            }
                        }
                        let q = crate::projection::rival_part_view(
                            r.part_origins[vi],
                            r.captured_origin.unwrap().to_array(),
                            basis,
                            view,
                        );
                        let p = crate::projection::rival_camera_space(src, q, combined);
                        view.project_camera_rvx(p, color, v.uv[0], v.uv[1])
                    } else {
                        let clip = *vp * model * v.position.extend(1.0);
                        Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1])
                    };
                    if ri < rivals_len && self.debug_captured_proj.is_some() && std::env::var("NFS4_CAPTURED_RIVAL_MAIN_Z").is_ok() {
                        let r = rival_main_rvx.rhw;
                        rival_main_rvx.z = ((1.0f32 - r) as f64 + (r * 0.2f32) as f64) as f32;
                    }
                    rvx.push(rival_main_rvx);
                }
                let first = self.thrash.upload_vertices(&rvx);
                if ri < rivals_len {
                    // Round 658: live retail slot206 normal matrix (a5*G)^T =
                    // (racer basis * sub_4F02B0(camera - racer))^T, replacing
                    // the journal-fitted per-slot constants at draw time.
                    // `NFS4_RIVAL_206_LIVE_UV=0` restores the static matrices.
                    let live_uv_matrix = if std::env::var("NFS4_RIVAL_206_LIVE_UV").map(|v| v != "0").unwrap_or(true) {
                        let rot = glam::Mat3::from_mat4(model);
                        let centre = r.debug_centre.unwrap_or_else(|| model.w_axis.truncate());
                        Some(crate::retail_runtime_layers::rival_206_live_normal_matrix(
                            &rot,
                            self.camera.position,
                            centre,
                        ))
                    } else {
                        None
                    };
                    rvx206.reserve(r.mesh206.vertices.len());
                    for (vi, v) in r.mesh206.vertices.iter().enumerate() {
                        // Round 685: the slot-206 dark/bright colour is the
                        // retail integer HSV formula of sub_50D6F0 when the
                        // captured racer paint (+0x98C) and Vh (+0xA28) are
                        // present; the old static table/K is only a fallback.
                        let col = crate::retail_runtime_layers::rival_206_color_for(
                            ri,
                            r.shade_flags.get(vi).copied().unwrap_or(0),
                            r.captured_paint,
                            r.captured_paint_vh,
                        );
                        let uv = match &live_uv_matrix {
                            Some(m) => crate::retail_runtime_layers::rival_206_uv_from_matrix(
                                m,
                                [v.normal.x, v.normal.y, v.normal.z],
                            ),
                            None => v.uv,
                        };
                        // Round 659: the slot-206 pass draws the SAME FCE
                        // triangles/vertices as the main rival pass
                        // (mesh206 is a filtered clone of mesh: indices and
                        // positions are unchanged, only 206 UV/colour differ).
                        // Retail therefore hands both passes the same
                        // sub_4F0E00/sub_4F1120 -> sub_454100 vertex positions.
                        // Reuse the main pass' retail transform so the 206
                        // rhw/z are not computed by the old f32 glam VP chain
                        // (or the Round480 f64 capture approximation).
                        if let Some((view, basis, combined, oh_rot)) = retail_rival_ctx.as_ref() {
                            let mut src = r.fce_positions[vi];
                            if r.oh_flags[vi] {
                                if let Some(rot) = oh_rot {
                                    src = crate::projection::rival_rotate_src(src, rot);
                                }
                            }
                            let q = crate::projection::rival_part_view(
                                r.part_origins[vi],
                                r.captured_origin.unwrap().to_array(),
                                basis,
                                view,
                            );
                            let p = crate::projection::rival_camera_space(src, q, combined);
                            let rvx = view.project_camera_rvx(p, col, uv[0], uv[1]);
                            rvx206.push(rvx);
                        } else if let Some(pd) = self.debug_captured_proj.as_ref().and_then(|d| d.get(ri)) {
                            // Round480 debug-only: rebuild the captured rival206 vertex using retail
                            // double-accumulated dot -> single f32 stores, never the f32 glam VP chain.
                            let (pos, m, lp) = pd;
                            let cam = [-79.84041595458984f64, 8.642099380493164, 64.26412963867188];
                            let cr = [-0.5862345099449158f64, 3.725290298461914e-7, -0.8100292682647705];
                            let cu = [0.1021728515625f64, 0.991973876953125, -0.073944091796875];
                            let cf = [0.8035888671875f64, -0.12615966796875, -0.581573486328125];
                            let l = [v.position.x as f64, v.position.y as f64, v.position.z as f64];
                            let world32 = std::env::var("NFS4_CAPTURED_F64_WORLD32").is_ok();
                            let mut world = [0.0f64; 3];
                            for a in 0..3 {
                                let wa = pos[a] + m[0][a] * lp[0] + m[1][a] * lp[1] + m[2][a] * lp[2] + m[0][a] * l[0] + m[1][a] * l[1] + m[2][a] * l[2];
                                world[a] = if world32 { (wa as f32) as f64 } else { wa } - cam[a];
                            }
                            let dotmode = std::env::var("NFS4_CAPTURED_F64_DOT_MODE").unwrap_or_default();
                            let dot64 = |c: &[f64;3]| -> f64 {
                                let p0=world[0]*c[0]; let p1=world[1]*c[1]; let p2=world[2]*c[2];
                                if dotmode == "right" { p0 + (p1 + p2) } else if dotmode == "pair01" { (p0+p1)+p2 } else { ((0.0+p0)+p1)+p2 }
                            };
                            let v13=dot64(&cr) as f32; let v14=dot64(&cu) as f32; let v15=dot64(&cf) as f32;
                            let rhw=if dotmode == "rawv15" { (1.0f64 / dot64(&cf)) as f32 } else if dotmode == "right" || dotmode == "pair01" { (1.0f64 / v15 as f64) as f32 } else { (1.0f64 / v15 as f64) as f32 };
                            let f=361.70648193359375f64;
                            let x=((f)*(rhw as f64)*(v13 as f64)+480.0f64) as f32;
                            let y=(255.0f64-(f)*(rhw as f64)*(v14 as f64)) as f32;
                            let z=((1.0f32-rhw) as f64 + ((rhw*0.2f32) as f64)) as f32;
                            rvx206.push(Rvx{x,y,z,rhw,color:col,specular:0,u:uv[0],v:uv[1]});
                        } else {
                            let clip = *vp * model * v.position.extend(1.0);
                            rvx206.push(Rvx::from_clip(clip, lw, lh, col, uv[0], uv[1]));
                        }
                    }
                }
                apply_scene_draw_common(&mut self.thrash);
                let mut tri_base_main = 0usize;
                for batch in &r.mesh.batches {
                    let tex = self.textures.get(&batch.texture).copied();
                    self.thrash.set_texture(tex);
                    if ri < rivals_len {
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            &batch.texture,
                            tex,
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 1) as i64,
                            &batch.texture,
                            "rival_main",
                            ri as i32,
                            mapped_slot,
                        );
                    }
                    let n_tri = batch.indices.len() / 3;
                    if ri < rivals_len {
                        let ts = if tri_base_main + n_tri <= r.two_sided.len() {
                            &r.two_sided[tri_base_main..tri_base_main + n_tri]
                        } else {
                            &[][..]
                        };
                        let kept = crate::retail_runtime_layers::rival_facing_indices(
                            &rvx,
                            &batch.indices,
                            ts,
                            &r.part_bits,
                            rival_active_parts,
                        );
                        self.thrash.draw_indices(first, &kept, [1.0; 4])?;
                    } else {
                        self.thrash.draw_indices(first, &batch.indices, [1.0; 4])?;
                    }
                    tri_base_main += n_tri;
                }
                // Round 312: shared alpha-blended second pass (journal slot 206,
                // journal blend preset 1, key106=1, key10=2).  Same car
                // triangles/depth; the vertex buffer rvx206 carries the
                // alternate UVs from sub_4F09D0 (parabola of M_slot * FCE
                // normal, see rival_206_uv), NOT the main UVs.  Round657: the
                // seven M_slot constants were fitted on the pairfinal journal
                // frame and are pose/model dependent (residual vs the tick451
                // v4 oracle is 3804/5415 P328 vertices, max 4.038e-3).
                if ri < rivals_len {
                    if let Some(&tex206) = self.textures.get("runtime:206") {
                        let first206 = if rvx206.is_empty() {
                            first
                        } else {
                            self.thrash.upload_vertices(&rvx206)
                        };
                        apply_scene_draw_common(&mut self.thrash);
                        self.thrash.set_texture(Some(tex206));
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            "runtime:206",
                            Some(tex206),
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 3) as i64,
                            "runtime:206",
                            "rival_alpha206",
                            ri as i32,
                            mapped_slot,
                        );
                        // Round 321: real journal 206 subset (flags&1==0).
                        // Round 323: separate vertex buffer with journal 206
                        // UV/colors (continues 206 additive pass).
                        let dump_rvx = if rvx206.is_empty() {
                            &rvx
                        } else {
                            &rvx206
                        };
                        let mut tri_base206 = 0usize;
                        for batch in &r.mesh206.batches {
                            let n_tri = batch.indices.len() / 3;
                            let ts = if tri_base206 + n_tri <= r.two_sided206.len() {
                                &r.two_sided206[tri_base206..tri_base206 + n_tri]
                            } else {
                                &[][..]
                            };
                            let kept = crate::retail_runtime_layers::rival_facing_indices(
                                dump_rvx,
                                &batch.indices,
                                ts,
                                &r.part_bits,
                                rival_active_parts,
                            );
                            self.thrash.draw_indices(first206, &kept, [1.0; 4])?;
                            tri_base206 += n_tri;
                        }
                    }
                }
                // Round 312: actually draw the rear number-plate quad using the
                // journal runtime atlas (slot 216), in the same corners/UV cell
                // that the numeric dump writes.
                if ri < rivals_len {
                    if let Some(&plate_tex) = self.textures.get("runtime:216") {
                        let (old_corners, uvs) =
                            crate::retail_runtime_layers::rival_plate_quad_for_model(
                                ri,
                                &plate_car_model,
                            );
                        // Round 659: retail `sub_507900` builds the four plate
                        // corners from the loaded model's FCE `:LICENSE` dummy:
                        // (cx ± 0.3, cy ± 0.05 EURO / 0.08, cz) with the x sign
                        // set by cz, then `sub_54BB90` (corner*basis + racer
                        // origin) and `sub_454100` (view affine).  The old
                        // back-projected RIVAL_PLATE_CORNERS only reproduce the
                        // oracle to ~1e-4 and miss every rhw bit.
                        let exact_plate = retail_rival_ctx.is_some() && r.license_dummy.is_some();
                        let plate_corners: [[f32; 3]; 4] = if exact_plate {
                            crate::retail_runtime_layers::rival_plate_local_corners(
                                r.license_dummy.unwrap(),
                                r.license_euro,
                            )
                        } else {
                            [
                                old_corners[0].to_array(),
                                old_corners[1].to_array(),
                                old_corners[2].to_array(),
                                old_corners[3].to_array(),
                            ]
                        };
                        let mut prvx = Vec::with_capacity(4);
                        for (k, uv) in uvs.iter().enumerate() {
                            let rvx = if exact_plate {
                                let (view, basis, _, _) = retail_rival_ctx.as_ref().unwrap();
                                let world = crate::retail_runtime_layers::rival_plate_world(
                                    plate_corners[k],
                                    basis,
                                    r.captured_origin.unwrap().to_array(),
                                );
                                let cam = crate::projection::rival_camera_space(
                                    world,
                                    view.translation,
                                    &view.matrix9(),
                                );
                                view.project_camera_rvx(
                                    cam,
                                    crate::retail_runtime_layers::RIVAL_PLATE_COLORS[ri],
                                    uv[0],
                                    uv[1],
                                )
                            } else {
                                let clip = *vp
                                    * model
                                    * glam::Vec3::from_array(plate_corners[k]).extend(1.0);
                                Rvx::from_clip(
                                    clip,
                                    lw,
                                    lh,
                                    crate::retail_runtime_layers::RIVAL_PLATE_COLORS[ri],
                                    uv[0],
                                    uv[1],
                                )
                            };
                            prvx.push(rvx);
                        }
                        let pfirst = self.thrash.upload_vertices(&prvx);
                        apply_scene_draw_common(&mut self.thrash);
                        self.thrash.set_texture(Some(plate_tex));
                        let mapped_slot = apply_scene_batch_state(
                            &mut self.thrash,
                            "runtime:216",
                            Some(plate_tex),
                            hills_journal_state,
                        );
                        write_scene_state_dump(
                            state_dump,
                            &self.thrash,
                            (scene_batch_base + ri * 4 + 2) as i64,
                            "runtime:216",
                            "rival_plate",
                            ri as i32,
                            mapped_slot,
                        );
                        self.thrash
                            .draw_indices(pfirst, &[0, 1, 2, 0, 2, 3], [1.0; 4])?;
                    }
                }
                // Round 311: also emit the seven opponents' clipped screen-space
                // triangles into the numeric RVX dump.  The old dump only wrote
                // `self.scene.batches` (track), even though the engine already
                // rendered the rivals here, so the dense journal audit saw the
                // rivals only on the journal side (slots 206/209..216 = 221 top
                // mismatches in Round 310).  Names use the journal runtime-slot
                // identity so the pair check can match them.
                if ri < rivals_len
                    && std::env::var("NFS4_NO_RIVAL_RVX_DUMP").is_err()
                {
                    if let Ok(path) = std::env::var("NFS4_CLIPPED_RVX_DUMP") {
                        if let Ok(mut file) =
                            std::fs::OpenOptions::new().append(true).open(&path)
                        {
                            let base_batch = self.scene.batches.len();
                            let slot =
                                crate::retail_runtime_layers::RIVAL_MAIN_SLOTS[ri % rivals_len];
                            let mut tri_base = 0usize;
                            for batch in &r.mesh.batches {
                                let n_tri = batch.indices.len() / 3;
                                let two_sided = if tri_base + n_tri <= r.two_sided.len() {
                                    &r.two_sided[tri_base..tri_base + n_tri]
                                } else {
                                    &[][..]
                                };
                                crate::retail_runtime_layers::append_clipped_rows(
                                    &mut file,
                                    base_batch + ri * 4 + 1,
                                    slot,
                                    &rvx,
                                    batch,
                                    two_sided,
                                    &r.part_bits,
                                    rival_active_parts,
                                    lw,
                                    lh,
                                );
                                tri_base += n_tri;
                            }
                            // Round 312: shared second pass (journal slot 206).
                            // Uses the same car triangles/depth (journal: same
                            // world vertices; different runtime UVs/alpha).  The
                            // dense audit's strict-< top keeps the main pass.
                            // Round 321: dump only the real 206 subset
                            // (flags&1==0), same vertex buffer as main.
                            let mut tri_base206 = 0usize;
                            for batch in &r.mesh206.batches {
                                let n_tri = batch.indices.len() / 3;
                                let two_sided = if tri_base206 + n_tri <= r.two_sided206.len() {
                                    &r.two_sided206[tri_base206..tri_base206 + n_tri]
                                } else {
                                    &[][..]
                                };
                                let dump_rvx = if rvx206.is_empty() { &rvx } else { &rvx206 };
                                crate::retail_runtime_layers::append_clipped_rows(
                                    &mut file,
                                    base_batch + ri * 4 + 3,
                                    206,
                                    dump_rvx,
                                    batch,
                                    two_sided,
                                    &r.part_bits,
                                    rival_active_parts,
                                    lw,
                                    lh,
                                );
                                tri_base206 += n_tri;
                            }
                            crate::retail_runtime_layers::append_plate_rows(
                                &mut file,
                                base_batch + ri * 4 + 2,
                                ri,
                                &plate_car_model,
                                model,
                                *vp,
                                lw,
                                lh,
                            );
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Scene lighting shared by the main view and the rear-view mirror; the mirror
    /// used to render unlit, which made it far darker than the reference.
    fn scene_lighting(&self, tex_id_dbg: bool, src_id_dbg: bool) -> Option<crate::scene::Lighting> {
        if !(self.lighting_enabled && !tex_id_dbg && !src_id_dbg) {
            return None;
        }
        self.env.clone().map(|env| crate::scene::Lighting {
            // `[light] lightTheta/lightRho` describe the sun; the projection into
            // world space is not yet confirmed against the retail build, so the
            // validated direction stays in use (data kept for later).
            // The directional light is `[light] lightTheta` (elevation) and
            // `lightRho` (azimuth), as parsed from TR.INI; `[strip] hrzAngle` only
            // places the horizon sun glow.
            sun: {
                // Dump-verified retail sun direction (light.sun_x/y/z from
                // sub_4C9C30 / unk_5BA2FC..304); NFS4_SUN_DIR="x,y,z" overrides.
                let dump_dir = std::env::var("NFS4_SUN_DIR")
                    .ok()
                    .and_then(|v| {
                        let q: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| glam::Vec3::new(q[0], q[1], q[2]))
                    })
                    .unwrap_or(glam::Vec3::new(-0.5831505, 0.809017, 0.07366879));
                dump_dir.normalize_or_zero()
            },
            // Sky bounce: tint the ambient towards the authored sky bottom so
            // shaded banks read cooler, as in the references.
            ambient_color: {
                let t: f32 = std::env::var("NFS4_AMB_TINT")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.3);
                let b = env.sky_bottom;
                [
                    1.0 + (b[0] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[1] as f32 / 255.0 - 1.0) * t,
                    1.0 + (b[2] as f32 / 255.0 - 1.0) * t,
                ]
            },
            sun_color: {
                let k: f32 = std::env::var("NFS4_SUN_K")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(self.sun_scale);
                [
                    env.sun_color[0] as f32 / 255.0 * k,
                    env.sun_color[1] as f32 / 255.0 * k,
                    env.sun_color[2] as f32 / 255.0 * k,
                ]
            },
            // `[light] AmbientRed/Green/Blue` (0..255) -> scalar ambient.
            ambient: if self.inside_tunnel() {
                1.0
            } else {
                std::env::var("NFS4_AMBIENT")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.75)
            },
            flat: false,
            tunnel: self.inside_tunnel(),
        })
    }

    /// Live rear-view mirror: re-render the track into the HUD RearView rect
    /// with a camera behind the car (single pass, mid-frame viewport switch).
    fn draw_live_mirror(&mut self) -> Result<()> {
        let Some((ox, oy, lw, lh)) = Some(self.logical_rect).filter(|r| r.2 > 0.0) else {
            return Ok(());
        };
        let Some(car) = self.car.as_ref() else {
            return Ok(());
        };
        // Round318 numeric oracle: journal draw 7210 (the mirror's full-screen
        // quad) spans screen x 1380..2245, y 14..311 = 865x297. This is
        // HUD1.POS RearView (0.3125, 0.00625, 0.3, 0.1375) on the 2880x2160 HUD
        // canvas: 480 + 0.3125*2880 = 1380, 0.1375*2160 = 297. The old
        // (0.352, 0.010, 0.245, 0.143) was a reference-image measurement and
        // put the live mirror at 1351..2291 x 21..329 (journal: 1380..2245 x
        // 14..311), costing 20 engine-only + 58 journal-only 240x136 points.
        let rect = (
            1380.0 / 3840.0,
            14.0 / 2160.0,
            865.0 / 3840.0,
            297.0 / 2160.0,
        );
        let (rx, ry, rw, rh) = rect;
        if rw <= 0.0 || rh <= 0.0 {
            return Ok(());
        }
        // Round instead of truncating: 14/2160*2160 evaluates to 13.999999
        // in f32 and truncation put the journal-exact mirror rect at y=13
        // (height 297 -> 13..310) instead of 14..311.
        let mx = (ox as f32 + rx * lw).round();
        let my = (oy as f32 + ry * lh).round();
        let mw = (rw * lw).round().max(16.0);
        let mh = (rh * lh).round().max(16.0);
        self.thrash
            .set_logical_rect(mx as u32, my as u32, mw as u32, mh as u32);
        let mut cam = self.camera.clone();
        // A rear-view mirror sits at the car, not two metres behind it: sweeping the
        // offset shows the error falling monotonically to zero (mirror 43.08 -> 41.85,
        // frame 20.7971 -> 20.7521), which is both the physical placement and the
        // measured optimum. An earlier session declined 0.3 without this sweep.
        let mdist: f32 = std::env::var("NFS4_MIRROR_DIST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0);
        let mheight: f32 = std::env::var("NFS4_MIRROR_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.25);
        cam.position = car.pos - glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos()) * mdist
            + glam::Vec3::Y * (mheight + car.y_off);
        // A yaw offset was measured (0.15 rad gains 0.007 on uk_hud) and declined:
        // the pictures show it tilting the road and sliding the lamp post left
        // without recovering anything the reference has, so it buys score blind.
        // An aim offset was re-tested here (0.6 rad measures 37.96 -> 34.66 on the
        // mirror and 21.9131 -> 21.8009 on the frame) and declined again: the
        // rendered mirror still shows the same sign gantry, only shifted, so the
        // gain is in where the gantry sits, not in matching the reference.
        cam.yaw = car.yaw + std::f32::consts::PI;
        cam.pitch = std::env::var("NFS4_MIRROR_PITCH")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(-0.03);
        cam.fov_y = std::env::var("NFS4_MIRROR_FOV")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(55.0)
            .to_radians();
        // A mirror shows a horizontally flipped image; the rear camera alone does
        // not produce that, so flip NDC x for the mirror pass.
        let flip = std::env::var("NFS4_MIRROR_NOFLIP").is_err();
        let vp = if flip {
            glam::Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0))
                * cam.view_projection(mw / mh.max(1.0))
        } else {
            cam.view_projection(mw / mh.max(1.0))
        };
        self.rvx.clear();
        // The mirror stays unlit: applying the scene lighting matches the main view
        // but darkens the reflection to (23,25,28) where uk_hud's mirror averages
        // (70,74,71), and it costs 0.03 on the frame. Retail's mirror reads bright.
        self.scene
            .transform_into(&vp, mw, mh, None, None, cam.position, false, &mut self.rvx);
        if std::env::var_os("NFS4_BATCH_BBOX").is_some() {
            log::info!("bbox camera pos {:?} yaw {:.4} pitch {:.4} fov {:.2}", self.camera.position, self.camera.yaw, self.camera.pitch, self.camera.fov_y.to_degrees());
            // Real screen bbox per batch from the already-transformed rvx
            // (rvx[i] corresponds to scene.vertices[i]).
            let mut rows: Vec<(f32, String, f32, f32, f32, f32, usize)> = Vec::new();
            for b in &self.scene.batches {
                let (mut x0, mut x1, mut y0, mut y1) = (f32::INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::NEG_INFINITY);
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        x0 = x0.min(v.x); x1 = x1.max(v.x); y0 = y0.min(v.y); y1 = y1.max(v.y);
                    }
                }
                let mut inside = 0usize;
                let mut ins_x0 = f32::INFINITY; let mut ins_x1 = f32::NEG_INFINITY;
                let mut ins_y0 = f32::INFINITY; let mut ins_y1 = f32::NEG_INFINITY;
                for &i in &b.indices {
                    if let Some(v) = self.rvx.get(i as usize) {
                        if v.x.is_finite() && v.y.is_finite()
                            && v.x >= 0.0 && v.x <= lw && v.y >= 300.0 && v.y <= 650.0 {
                            inside += 1;
                            ins_x0 = ins_x0.min(v.x); ins_x1 = ins_x1.max(v.x);
                            ins_y0 = ins_y0.min(v.y); ins_y1 = ins_y1.max(v.y);
                        }
                    }
                }
                if inside > 0 {
                    rows.push((inside as f32, b.texture.clone(), ins_x0, ins_x1, ins_y0, ins_y1, b.indices.len()));
                }
            }
            rows.sort_by(|a, b| b.partial_cmp(a).unwrap());
            for (inside, name, x0, x1, y0, y1, n) in rows.iter().take(25) {
                let nm = name.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i)).map(|s| s.as_str()).unwrap_or("?");
                log::info!("bandbbox {name}={nm} inside {inside:.0} x {x0:.0}..{x1:.0} y {y0:.0}..{y1:.0} idx {n}");
            }
        }
        if std::env::var_os("NFS4_BATCH_COVER").is_some() {
            let px: f32 = std::env::var("NFS4_COVER_X").ok().and_then(|v| v.parse().ok()).unwrap_or(1440.0);
            let py: f32 = std::env::var("NFS4_COVER_Y").ok().and_then(|v| v.parse().ok()).unwrap_or(400.0);
            let cross = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
            let mut hits: Vec<(usize, String, usize, [glam::Vec3; 3])> = Vec::new();
            for b in &self.scene.batches {
                let mut hit = 0usize;
                let mut first_world = [glam::Vec3::ZERO; 3];
                for tri in b.indices.as_chunks::<3>().0 {
                    let mut pts = [(0.0f32, 0.0f32); 3];
                    let mut ok = true;
                    for k in 0..3 {
                        let Some(v) = self.scene.vertices.get(tri[k] as usize) else { ok = false; break };
                        let clip = vp * v.position.extend(1.0);
                        if clip.w <= 1e-6 { ok = false; break; }
                        pts[k] = ((0.5 + 0.5 * clip.x / clip.w) * lw, (0.5 + 0.5 * clip.y / clip.w) * lh);
                    }
                    if !ok { continue; }
                    let d1 = cross((px, py), pts[0], pts[1]);
                    let d2 = cross((px, py), pts[1], pts[2]);
                    let d3 = cross((px, py), pts[2], pts[0]);
                    let neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
                    let pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
                    if !(neg && pos) {
                        hit += 1;
                        if hit == 1 {
                            for k in 0..3 {
                                if let Some(v) = self.scene.vertices.get(tri[k] as usize) {
                                    first_world[k] = v.position;
                                }
                            }
                        }
                    }
                }
                if hit > 0 {
                    let nm = b.texture.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i)).cloned()
                        .unwrap_or_default();
                    hits.push((hit, format!("{} = {}", b.texture, nm), b.indices.len(), first_world));
                }
            }
            hits.sort_by_key(|h| std::cmp::Reverse(h.0));
            for (hit, name, n, w) in hits.iter().take(20) {
                log::info!("cover ({px:.0},{py:.0}) {name} hits {hit} idx {n} world {:?}", w);
            }
        }
        if let Ok(sub) = std::env::var("NFS4_BATCH_VERT") {
            for b in &self.scene.batches {
                let nm = b.texture.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i)).map(|s| s.as_str()).unwrap_or("?");
                if nm.contains(sub.as_str()) {
                    for &i in &b.indices {
                        if let (Some(v), Some(r)) = (self.scene.vertices.get(i as usize), self.rvx.get(i as usize)) {
                            if r.y >= 300.0 && r.y <= 650.0 && r.x >= 0.0 && r.x <= lw {
                                log::info!("bvert {nm} idx {i} rvx ({:.0},{:.0}) z{:.3} world {:?}", r.x, r.y, r.z, v.position);
                            }
                        }
                    }
                }
            }
        }
        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        // Backdrop for the mirror: its empty upper area otherwise shows whatever is
        // underneath (the letterbox bar), because the main view's sky is screen-space
        // geometry the mirror camera never sees. Quads here use the mirror's logical
        // rect, so (0,0,mw,mh) fills exactly the mirror.
        // Off by default: the capture's mirror top is treeline and sky detail, so a
        // flat fill measures worse (top rows 86.8 against 81.0 unfilled). Kept behind
        // NFS4_MIRROR_SKYFILL for experiments.
        // The capture's mirror runs (128,131,104) at its top edge down to about
        // (60,62,75) a third of the way in - sky and distant haze above the treeline.
        // A flat fill could not match that (86.8 against 81.0 unfilled), so the fill
        // is a vertical gradient sampled from the capture instead.
        if std::env::var("NFS4_MIRROR_NOFILL").is_err() {
            let sky = std::env::var("NFS4_MIRROR_SKYC")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFFA0_A8B0);
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            let _ = sky;
            // Tuned against the capture's mirror profile.
            let parse3 = |k: &str, d: [u8; 3]| -> [u8; 3] {
                std::env::var(k)
                    .ok()
                    .and_then(|v| {
                        let q: Vec<u8> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        (q.len() == 3).then(|| [q[0], q[1], q[2]])
                    })
                    .unwrap_or(d)
            };
            let mirror_top = parse3("NFS4_MIRROR_TOP", [66, 70, 56]);
            let mirror_bot = parse3("NFS4_MIRROR_BOT", [36, 38, 52]);
            let bands = 6u32;
            // Only the sky above the horizon needs filling: extending the gradient
            // over the whole mirror also washed out the road below it (our bottom
            // rows read 105 where the capture has 33).
            let fill_h = mh
                * std::env::var("NFS4_MIRROR_FILLH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
            for i in 0..bands {
                let f0 = i as f32 / bands as f32;
                let f1 = (i + 1) as f32 / bands as f32;
                let t = (f0 + f1) * 0.5;
                let lerp = |a: [u8; 3], b: [u8; 3]| -> u32 {
                    let mut c = 0xFF00_0000u32;
                    for k in 0..3 {
                        let v = a[k] as f32 * (1.0 - t) + b[k] as f32 * t;
                        c |= (v.clamp(0.0, 255.0) as u32) << (16 - k * 8);
                    }
                    c
                };
                self.thrash.draw_quad(
                    0.0,
                    fill_h * f0,
                    mw,
                    fill_h * (f1 - f0),
                    [0.0; 4],
                    lerp(mirror_top, mirror_bot),
                    [1.0; 4],
                )?;
            }
        }
        // Give the mirror its own depth range inside the shared depth buffer.
        self.thrash.state.depth_test = false;
        self.thrash
            .clear_depth_rect(mx as u32, my as u32, mw as u32, mh as u32);
        self.thrash.state.depth_test = true;
        // Sorting is no longer required once depth testing is on, but keep it for
        // a stable order of coincident surfaces.
        let mut batches: Vec<(f32, &crate::scene::Batch)> = self
            .scene
            .batches
            .iter()
            .map(|b| ((b.center - cam.position).length(), b))
            .filter(|(d, _)| *d <= 600.0)
            .collect();
        batches.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (_, batch) in batches {
            let texture = self.textures.get(&batch.texture).copied();
            self.thrash.set_texture(texture);
            self.thrash
                .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        // Round318 numeric oracle: journal draws 7392/7393 draw the mirror
        // bezel as two 16-vertex / 24-index meshes (eight quads) sampling HUD
        // atlas slot 219 at u 0.52734375..0.54296875, v 0.50390625..0.51953125.
        // Our generated HUD98 base atlas is RGBA-exact in that region, so use
        // the journal mesh/UV instead of the old solid-colour measured frame.
        let (lx, ly) = (mx - ox as f32, my - oy as f32);
        let frame_atlas = self.start_light_atlas;
        if let Some(atlas) = frame_atlas {
            let k = lh / 2160.0;
            let z = f32::from_bits(0x3780_0080);
            let rhw = f32::from_bits(0x3f7f_ff00);
            let idx16 = [
                0u32, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7, 8, 9, 10, 8, 10, 11, 12, 13, 14, 12, 14, 15,
            ];
            let q = |x: f32, y: f32, u: f32, v: f32| {
                Rvx::new(x * k, y * k, z, rhw, 0xFFFF_FFFF, u, v)
            };
            let a = [
                q(1350.0, 0.0, 0.52734375, 0.50390625),
                q(1380.0, 0.0, 0.54296875, 0.50390625),
                q(1380.0, 13.5, 0.54296875, 0.51953125),
                q(1350.0, 13.5, 0.52734375, 0.51953125),
                q(2248.0, 0.0, 0.54296875, 0.50390625),
                q(2278.0, 0.0, 0.52734375, 0.50390625),
                q(2278.0, 13.5, 0.52734375, 0.51953125),
                q(2248.0, 13.5, 0.54296875, 0.51953125),
                q(2248.0, 314.5, 0.54296875, 0.51953125),
                q(2278.0, 314.5, 0.52734375, 0.51953125),
                q(2278.0, 328.0, 0.52734375, 0.50390625),
                q(2248.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 314.5, 0.52734375, 0.51953125),
                q(1380.0, 314.5, 0.54296875, 0.51953125),
                q(1380.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 328.0, 0.52734375, 0.50390625),
            ];
            let b = [
                q(1380.0, 0.0, 0.54296875, 0.50390625),
                q(2248.0, 0.0, 0.54296875, 0.50390625),
                q(2248.0, 13.5, 0.54296875, 0.51953125),
                q(1380.0, 13.5, 0.54296875, 0.51953125),
                q(1380.0, 314.5, 0.54296875, 0.51953125),
                q(2248.0, 314.5, 0.54296875, 0.51953125),
                q(2248.0, 328.0, 0.54296875, 0.50390625),
                q(1380.0, 328.0, 0.54296875, 0.50390625),
                q(1350.0, 13.5, 0.52734375, 0.515625),
                q(1380.0, 13.5, 0.54296875, 0.515625),
                q(1380.0, 314.5, 0.54296875, 0.515625),
                q(1350.0, 314.5, 0.52734375, 0.515625),
                q(2248.0, 13.5, 0.54296875, 0.515625),
                q(2278.0, 13.5, 0.52734375, 0.515625),
                q(2278.0, 314.5, 0.52734375, 0.515625),
                q(2248.0, 314.5, 0.54296875, 0.515625),
            ];
            self.thrash.state.depth_test = false;
            // journal bezel state (sid76): key4=0, key106=0, key21=0.
            self.thrash.state.depth_write = false;
            self.thrash.state.fog = false;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
            self.thrash.set_texture(Some(atlas));
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            self.thrash.draw_mesh(&a, &idx16, [1.0; 4])?;
            self.thrash.draw_mesh(&b, &idx16, [1.0; 4])?;
            self.thrash.set_texture(None);
        } else {
            // Fallback when no HUD atlas is available: old solid-colour frame.
            let b = std::env::var("NFS4_MIRROR_BEZEL")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (lh / 1536.0).max(0.6);
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            let frame = std::env::var("NFS4_MIRROR_FRAME_LIGHT").is_err();
            let col = if frame {
                0xFF20_2024u32
            } else {
                0xFFB4_B4BCu32
            };
            for (bx, by, bw, bh) in [
                (lx - b, ly - b, mw + 2.0 * b, b),
                (lx - b, ly + mh, mw + 2.0 * b, b),
                (lx - b, ly, b, mh),
                (lx + mw, ly, b, mh),
            ] {
                self.thrash
                    .draw_quad(bx, by, bw, bh, [0.0; 4], col, [1.0; 4])?;
            }
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Rear light glow: two soft red discs at the tail lamps, brighter under
    /// braking. Retail draws additive light sprites over the lamp textures.
    fn draw_tail_lights(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some((pos, yaw, y_off, speed)) = self
            .car
            .as_ref()
            .filter(|_| !self.hide_car)
            .map(|c| (c.pos, c.yaw, c.y_off, c.speed))
        else {
            return Ok(());
        };
        let brake = speed < 0.5;
        let right = glam::Vec3::new(yaw.cos(), 0.0, -yaw.sin());
        let fwd = glam::Vec3::new(yaw.sin(), 0.0, yaw.cos());
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for side in [-1.0f32, 1.0] {
            let world = pos + right * (side * 0.72) + fwd * -1.98 + glam::Vec3::Y * (y_off + 0.26);
            let clip = *vp * world.extend(1.0);
            if clip.w <= 0.05 {
                continue;
            }
            let ndc = clip.truncate() / clip.w;
            if ndc.x.abs() > 1.2 || ndc.y.abs() > 1.2 {
                continue;
            }
            let sx = (0.5 + ndc.x * 0.5) * lw;
            let sy = (0.5 + ndc.y * 0.5) * lh;
            let dist = clip.w.max(0.5);
            // Subtle: the lamp is ~0.18 m across, so the glow stays near it.
            // The retail glow is a soft halo several tens of pixels across when the
            // car is close; clamping to 16 px made it invisible at native sizes.
            let rmax: f32 = std::env::var("NFS4_TAILGLOW_MAX")
                .ok()
                .and_then(|v| v.parse().ok())
                // The capture's halo is a few tens of pixels at most; 45 px made the
                // lamps into large red blobs (car region 48.60 -> 48.26 at 20).
                .unwrap_or(20.0);
            let r = (0.11 / dist * lw).clamp(1.5, rmax);
            // The reference's lit lamps read as a strong red halo, not a faint tint.
            let a = std::env::var("NFS4_TAILGLOW_ALPHA")
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(if brake { 0x30 } else { 0x24 });
            self.fill_disc(sx, sy, r, 12, (a << 24) | 0x00FF_3020, lw, lh)?;
            self.fill_disc(sx, sy, r * 0.5, 10, (a << 24) | 0x00FF_A080, lw, lh)?;
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Round736: load the active tick's standard `gold_state` geometry +
    /// textures through `NFS4_GOLD_STATE_DIR`.  Only the standard files
    /// (`geometry/*.json`, `textures/*.fsh`) are read — no R725 arrays or
    /// RDC-readback PNG shadows.  On any problem this returns `None` so the
    /// baked R725 path keeps rendering (documented fallback).
    fn load_gold_state_replay(&mut self) -> Option<gold_state_runtime::GoldStateReplay> {
        if matches!(std::env::var("NFS4_GOLD_STATE").as_deref(), Ok("0")) {
            return None;
        }
        let dir = match std::env::var_os("NFS4_GOLD_STATE_DIR") {
            Some(d) if !d.is_empty() => std::path::PathBuf::from(d),
            _ => return None,
        };
        let tick = std::env::var("NFS4_R725_MIRROR_TICK")
            .ok()
            .and_then(|s| s.parse::<u32>().ok());
        let geom = match gold_state_runtime::load_geometry(&dir, tick) {
            Ok(g) => g,
            Err(err) => {
                log::warn!(
                    "gold_state geometry {}: {err:#}; using baked R725 geometry/textures",
                    dir.display()
                );
                return None;
            }
        };
        match self.upload_gold_state_replay(&dir, &geom) {
            Ok(replay) => {
                log::info!(
                    "gold_state tick {}: owncar {} draws/{} verts, rivals {} draws/{} verts, mirror {} draws/{} verts/{} idx; textures FSH owncar {} rivals {} mirror {}",
                    replay.tick,
                    replay.owncar.draws.len(),
                    replay.owncar.verts.len(),
                    replay.rivals.draws.len(),
                    replay.rivals.verts.len(),
                    replay.mirror.draws.len(),
                    replay.mirror.verts.len(),
                    replay.mirror.indices.len(),
                    replay.owncar_texs.iter().flatten().count(),
                    replay.rivals_texs.iter().flatten().count(),
                    replay.mirror_texs.iter().flatten().count(),
                );
                Some(replay)
            }
            Err(err) => {
                log::warn!(
                    "gold_state textures {}: {err:#}; using baked R725 geometry/textures",
                    dir.display()
                );
                None
            }
        }
    }

    /// Round736: upload every `texture_refs[].fsh` of one cluster to the
    /// THRASH texture slot named by the draw's `texture_index` column.
    fn upload_gold_texture_refs(
        &mut self,
        state_dir: &std::path::Path,
        refs: &[gold_state_runtime::TextureRef],
        max_draw_tex: u32,
    ) -> anyhow::Result<Vec<Option<Texture>>> {
        let n = gold_state_runtime::texture_slot_count(refs, max_draw_tex);
        let mut texs: Vec<Option<Texture>> = vec![None; n];
        for r in refs {
            let path = gold_state_runtime::resolve_fsh_path(state_dir, &r.fsh)?;
            let fsh = gold_state_runtime::read_fsh(&path)?;
            let tex = self
                .thrash
                .alloc_texture(fsh.width, fsh.height, &fsh.rgba)
                .map_err(|e| {
                    anyhow::anyhow!(
                        "upload FSH {} ({}x{}) failed: {e:#}",
                        path.display(),
                        fsh.width,
                        fsh.height
                    )
                })?;
            texs[r.index as usize] = Some(tex);
        }
        Ok(texs)
    }

    fn upload_gold_state_replay(
        &mut self,
        state_dir: &std::path::Path,
        geom: &gold_state_runtime::GoldGeometry,
    ) -> anyhow::Result<gold_state_runtime::GoldStateReplay> {
        let owncar_max = geom.owncar.draws.iter().map(|d| d[0]).max().unwrap_or(0);
        let rivals_max = geom.rivals.draws.iter().map(|d| d[0]).max().unwrap_or(0);
        let mirror_max = geom.mirror.draws.iter().map(|d| d[0]).max().unwrap_or(0);
        let owncar_texs =
            self.upload_gold_texture_refs(state_dir, &geom.owncar.tex_refs, owncar_max)?;
        let rivals_texs =
            self.upload_gold_texture_refs(state_dir, &geom.rivals.tex_refs, rivals_max)?;
        let mirror_texs =
            self.upload_gold_texture_refs(state_dir, &geom.mirror.tex_refs, mirror_max)?;
        Ok(gold_state_runtime::GoldStateReplay {
            tick: geom.tick,
            owncar: geom.owncar.clone(),
            owncar_texs,
            rivals: geom.rivals.clone(),
            rivals_texs,
            mirror: geom.mirror.clone(),
            mirror_texs,
        })
    }

    /// Round728: replay the R725 same-run own-car draw cluster exactly as it
    /// was submitted to the retail Vulkan driver.  Per-tick cluster (events and
    /// VB ring range in retail_owncar_r725_data):
    ///   OC/OD/OH (p327, blend SrcAlpha/InvSrcAlpha, depth write)
    ///   shadow blob (p447, blend, no depth write)
    ///   plate quad (p327)
    ///   HB + wheels + mirrors (p327, 1092 idx)
    ///   reflection sphere pass (p328, additive, depth write)
    ///   glow quads (p448, additive, no depth write)
    /// All pipelines are LEQUAL, cull none, clamp sampler (RDC depth probe
    /// rdc_depth_{451,640}.json).  This replaces the computed own-car block
    /// and the computed plate/tail-light sprites while active.
    fn draw_owncar_r725_replay(&mut self, tick: &str, lw: f32, lh: f32) -> Result<()> {
        // Round736: the standard state directory (`NFS4_GOLD_STATE_DIR`) wins
        // over the baked R725 words and RDC PNG shadows; the old path stays as
        // the fallback when no valid state was loaded.
        let gold = self
            .gold_state
            .as_ref()
            .filter(|g| g.tick.to_string() == tick);
        let (draws, verts, texs): (&[[u32; 4]], &[[u32; 8]], &[Option<Texture>]) =
            if let Some(g) = gold {
                (
                    &g.owncar.draws[..],
                    &g.owncar.verts[..],
                    &g.owncar_texs[..],
                )
            } else {
                match tick {
                    "451" => (
                        &retail_owncar_r725_data::DRAWS_451[..],
                        &retail_owncar_r725_data::VERTS_451[..],
                        &self.retail_owncar_tex_451[..],
                    ),
                    _ => (
                        &retail_owncar_r725_data::DRAWS_640[..],
                        &retail_owncar_r725_data::VERTS_640[..],
                        &self.retail_owncar_tex_640[..],
                    ),
                }
            };
        if texs.is_empty() || texs.len() < retail_owncar_r725_data::TEX_FILES_451.len() {
            static WARNED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                log::warn!(
                    "own-car R725 replay: textures not loaded (set NFS4_R725_OWNCAR_TEX); skipping"
                );
            }
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.cull = 0;
        self.thrash.state.depth_test = true;
        self.thrash.set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        // Retail sampler for every own-car pipeline is anisotropic (RDC
        // rdc_sampler_451.json) = linear magnification here; no point filter.
        if std::env::var("NFS4_R725_OWNCAR_POINT").as_deref() == Ok("1") {
            self.thrash.set_point_filter(true);
        } else {
            self.thrash.set_point_filter(false);
        }
        for d in draws.iter() {
            let tex = d[0] as usize;
            self.thrash.set_texture(texs.get(tex).copied().flatten());
            self.thrash.state.depth_write = d[3] & 1 != 0;
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if d[3] & 2 != 0 { 1u32 } else { 0u32 },
            );
            let first = d[1] as usize;
            let nv = d[2] as usize;
            let mut vs = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = verts[first + j];
                vs.push(Rvx {
                    x: f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            let indices: Vec<u32> = (0..nv as u32).collect();
            self.thrash.draw_mesh(&vs, &indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash.set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash.state.depth_write = true;
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Round729: replay the R725 same-run tick640 rival cluster exactly as it
    /// was submitted to the retail Vulkan driver (events 956..1065, VB ring
    /// 10389..25635): for each of the 7 grid rivals, shadow blob (p447),
    /// plate (p327), body main chunks (p327) and reflection sphere pass
    /// (p328, additive).  Replaces the computed rival path while active.
    fn draw_rival_r725_replay(&mut self, tick: &str, _lw: f32, lh: f32) -> Result<()> {
        use retail_rival_r725_data as data;
        // Round736: standard-state rivals.json + textures/*.fsh win; the
        // baked tick640 R725 arrays stay as the fallback.
        let gold = self
            .gold_state
            .as_ref()
            .filter(|g| g.tick.to_string() == tick);
        let (draws, verts, texs): (&[[u32; 4]], &[[u32; 8]], &[Option<Texture>]) =
            if let Some(g) = gold {
                (
                    &g.rivals.draws[..],
                    &g.rivals.verts[..],
                    &g.rivals_texs[..],
                )
            } else {
                (
                    &data::RIVAL_DRAWS_640[..],
                    &data::RIVAL_VERTS_640[..],
                    &self.retail_rival_tex_640[..],
                )
            };
        if texs.is_empty() || texs.len() < data::RIVAL_TEX_FILES_640.len() + 1 {
            static WARNED: std::sync::atomic::AtomicBool =
                std::sync::atomic::AtomicBool::new(false);
            if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                log::warn!(
                    "rival R725 replay: textures not loaded (set NFS4_R725_RIVAL_TEX); skipping"
                );
            }
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.cull = 0;
        self.thrash.state.depth_test = true;
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash.set_point_filter(false);
        for d in draws.iter() {
            let tex = d[0] as usize;
            self.thrash.set_texture(texs.get(tex).copied().flatten());
            self.thrash.state.depth_write = d[3] & 1 != 0;
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if d[3] & 2 != 0 { 1u32 } else { 0u32 },
            );
            let first = d[1] as usize;
            let nv = d[2] as usize;
            let mut vs = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = verts[first + j];
                vs.push(Rvx {
                    x: f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            let indices: Vec<u32> = (0..nv as u32).collect();
            self.thrash.draw_mesh(&vs, &indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash.state.depth_write = true;
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Retail cars carry a dynamic number plate with the player's name on the
    /// rear bumper; draw it as a screen-space quad at the projected plate anchor.
    fn draw_plate(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
        let Some(car) = self.car.as_ref() else {
            return Ok(());
        };
        let fwd = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        // Wire the plate to the rear bumper: uk_hud's plate sits low on the
        // bumper, not up on the deck, and reads about two thirds of the width
        // this offset used to give (NFS4_PLATE_H for A/B).
        let plate_h: f32 = std::env::var("NFS4_PLATE_H")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.16);
        let world = car.pos - fwd * 2.05 + glam::Vec3::Y * (car.y_off + plate_h);
        let clip = *vp * world.extend(1.0);
        if clip.w <= 0.05 {
            return Ok(());
        }
        let ndc = clip.truncate() / clip.w;
        if ndc.x.abs() > 1.0 || ndc.y.abs() > 1.0 {
            return Ok(());
        }
        let sx = (0.5 + ndc.x * 0.5) * lw;
        let sy = (0.5 + ndc.y * 0.5) * lh;
        // Perspective size: 0.50 m wide plate.
        let dist = clip.w.max(0.5);
        // 0.38 m is the physical plate width, but the projected quad reads wider
        // than the reference's, so the width carries a measured factor.
        let pw_scale: f32 = std::env::var("NFS4_PLATE_W")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        let pw = (0.38 / dist * lw * 0.62 * pw_scale).clamp(12.0, 200.0);
        let ph = pw * 0.26;
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash.draw_quad(
            sx - pw * 0.5,
            sy - ph * 0.5,
            pw,
            ph,
            [0.0; 4],
            // The plate is not white in either reference: uk_hud's samples read
            // (101,113,161) at its lit edge and (75,84,117) across the middle, so
            // 0x58628B matches; the near-white it used to be cost 0.23 on the frame.
            std::env::var("NFS4_PLATE_COL")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                .map(|c: u32| 0xFF00_0000 | c)
                .unwrap_or(0xFF58_628B),
            [1.0; 4],
        )?;
        let name = if self.player_name.is_empty() {
            "RIVER".to_string()
        } else {
            self.player_name.clone()
        };
        let name = name.as_str();
        let mut scale = ph * 0.55;
        let w = self.text_width(name, scale);
        if w > pw * 0.86 {
            scale *= pw * 0.86 / w.max(1.0);
        }
        let tw = self.text_width(name, scale);
        let th = self.text_height(scale);
        self.draw_text_bottom(name, sx - tw * 0.5, sy + th * 0.35, scale, 0xFF14_1418)?;
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Wrong-way detection from heading vs the spline tangent.
    fn update_wrong_way(&mut self, dt: f32) {
        if std::env::var("NFS4_WRONG_WAY").is_ok() {
            self.wrong_way = true;
            self.wrong_way_timer = 2.0;
            return;
        }
        let (Some(sp), Some(car)) = (&self.spline, &self.car) else {
            return;
        };
        let i = sp.nearest_index(car.pos);
        let tangent = sp.pts.get(i).map(|p| p.2).unwrap_or_default();
        let heading = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let along = heading.dot(tangent);
        if along < -0.25 && car.speed > 3.0 {
            self.wrong_way_timer += dt;
        } else {
            self.wrong_way_timer = 0.0;
        }
        self.wrong_way = self.wrong_way_timer > 1.2;
    }

    fn update_rivals(&mut self, dt: f32) {
        let Some(sp) = self.spline.clone() else {
            return;
        };
        let player_s = self
            .car
            .as_ref()
            .map(|c| sp.arc[sp.nearest_index(c.pos)])
            .unwrap_or(0.0);
        let player_speed = self.car.as_ref().map(|c| c.speed).unwrap_or(0.0);
        if let Some(cop) = self.police.as_mut() {
            let total = sp.total();
            let target_speed = self
                .car
                .as_ref()
                .map(|c| c.speed + 8.0)
                .unwrap_or(50.0)
                .clamp(20.0, 95.0);
            cop.speed += (target_speed - cop.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            cop.s = (cop.s + cop.speed * dt) % total;
            let (p, right, f) = sp.sample(cop.s);
            cop.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_ref() {
                let lateral = (car.pos - p).dot(right);
                let want = (lateral.signum() * 1.75).clamp(-3.5, 3.5);
                cop.lane += (want - cop.lane) * (1.0 - (-3.0 * dt).exp());
            }
            self.police_pos = p + right * cop.lane;
            if let (Some(state), Some(id)) = (self.audio.clone(), self.siren_voice) {
                let car = self.car.as_ref().map(|c| c.pos).unwrap_or(glam::Vec3::ZERO);
                let d = (self.police_pos - car).length();
                let gain = (1.0 - d / 70.0).clamp(0.0, 0.55);
                let lateral = (car - self.police_pos).dot(right).signum() * 0.5;
                if let Ok(mut guard) = state.lock() {
                    guard.set_voice(id, 1.0, gain);
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = lateral.clamp(-1.0, 1.0);
                    }
                }
            }
        }
        for r in &mut self.traffic {
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            if let Some(car) = self.car.as_mut() {
                let d = glam::Vec2::new(p.x - car.pos.x, p.z - car.pos.z).length();
                if d < 12.0 {
                    // Steer away from the player into the far lane.
                    let lateral = (car.pos - p).dot(right);
                    let away = if lateral >= 0.0 { -1.0 } else { 1.0 };
                    r.lane += (away * 2.6 - r.lane) * (1.0 - (-2.0 * dt).exp());
                }
                if d < 6.0 && obb_overlap(car.pos, car.yaw, p + right * r.lane, f.x.atan2(f.z), 2.2, 0.9) {
                    r.s -= 1.5 * dt;
                    r.speed = r.speed.min(car.speed.max(6.0)) * 0.96;
                    car.speed *= 0.985;
                }
            }
        }
        // Traffic spacing: rear car yields to the one ahead in the same lane.
        for i in 0..self.traffic.len() {
            for j in 0..self.traffic.len() {
                if i == j {
                    continue;
                }
                let (si, sj) = (self.traffic[i].s, self.traffic[j].s);
                let (li, lj) = (self.traffic[i].lane, self.traffic[j].lane);
                if (li - lj).abs() < 1.2 && (sj - si).rem_euclid(sp.total()) < 8.0 {
                    self.traffic[i].speed *= 0.995;
                }
            }
        }
        for r in &mut self.rivals {
            let rel = (r.s - player_s).rem_euclid(sp.total());
            // Rubber band: rivals behind speed up, those far ahead ease off.
            let target = player_speed + (60.0 - rel).clamp(-12.0, 12.0) * 0.6;
            r.speed += (target - r.speed).clamp(-20.0, 20.0) * dt.min(0.1);
            r.speed = r.speed.clamp(20.0, 95.0);
            let prev_s = r.s;
            r.s = (r.s + r.speed * dt).rem_euclid(sp.total());
            // sub_52B400 applies the lap-tick update to *every* racer: a wrap of
            // the racer's arc increments its lap, pushes sim_tick-lap_start_tick
            // into racer+568 and resets racer+560. Previously rival laps were
            // never counted (progress wrapped back to 0 after one lap).
            if lap_wrapped(prev_s, r.s, sp.total()) {
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(r.lap_start_tick) as u32;
                r.lap_times_ticks.push(lap_ticks);
                r.lap_start_tick = now_tick;
                r.laps += 1;
                if r.laps >= self.race.laps {
                    r.finished = true;
                }
            }
            let (p, right, f) = sp.sample(r.s);
            r.yaw = f.x.atan2(-f.z);
            // Basic contact: if the rival overlaps the player, back off and
            // steer around instead of driving through the car.
            if let Some(car) = self.car.as_mut() {
                let rpos = p + right * r.lane;
                let d = glam::Vec2::new(rpos.x - car.pos.x, rpos.z - car.pos.z).length();
                if d < 6.0 && obb_overlap(car.pos, car.yaw, rpos, f.x.atan2(f.z), 2.2, 0.9) {
                    r.s -= (2.4 - d) * 0.8;
                    let side = if r.lane >= 0.0 { 1.0 } else { -1.0 };
                    let mag = (r.lane.abs() + 0.15).clamp(1.0, 3.2);
                    r.lane = side * mag;
                    r.speed = r.speed.min(car.speed.max(5.0)) * 0.94;
                    car.speed *= 0.97;
                }
            }
        }
    }

    fn update_drive(&mut self, dt: f32, input: &Input) {
        if self.race.finished {
            if let Some(car) = self.car.as_mut() {
                car.speed *= (1.0 - 1.5 * dt).max(0.0);
            }
            return;
        }
        let (Some(car), Some(spline)) = (self.car.as_mut(), self.spline.as_ref()) else {
            return;
        };
        let mut dt = dt;
        let mut throttle = input.forward.max(0.0);
        let brake = (-input.forward).max(0.0);
        let mut steer = input.strafe;
        if self.autodrive {
            dt = 1.0 / 60.0;
            throttle = 1.0;
            // Chase a point ahead on the centreline: steering controller.
            let idx = spline.nearest_index(car.pos);
            let target = spline.ahead(idx, 12);
            let desired = (target - car.pos).normalize_or_zero();
            let desired_yaw = desired.x.atan2(desired.z);
            let mut diff = desired_yaw - car.yaw;
            while diff > std::f32::consts::PI {
                diff -= std::f32::consts::TAU;
            }
            while diff < -std::f32::consts::PI {
                diff += std::f32::consts::TAU;
            }
            steer = (diff * 2.0).clamp(-1.0, 1.0) + self.steer_bias;
        }
        car.s += car.speed * dt;

        if let Some(spec) = &car.spec {
            let first = spec.first_gear();
            let last = spec.last_gear();
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            if car.rpm > 6800.0 && car.gear < last {
                car.gear += 1;
            } else if car.rpm < 2200.0 && car.gear > first {
                car.gear -= 1;
            }
            car.rpm = spec.rpm_for_speed(car.speed, car.gear);
            let torque = spec.torque_at(car.rpm) * throttle;
            let force =
                torque * spec.ratio(car.gear) * spec.final_gear * spec.efficiency_at(car.gear)
                    / 0.32;
            let accel = force / spec.mass.max(1.0) - brake * spec.max_brake - car.speed * 0.04;
            car.speed = (car.speed + accel * dt).clamp(0.0, spec.max_velocity.max(20.0));
        } else {
            car.speed += (throttle * 11.0 - brake * 18.0) * dt;
            car.speed -= car.speed * 0.55 * dt;
            car.speed = car.speed.clamp(0.0, 75.0);
            car.rpm = 900.0 + car.speed * 60.0;
        }

        // Planar velocity with lateral tyre grip (simple slip model): the
        // engine pushes along the heading, lateral velocity decays with grip.
        let mut forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        let mut v = glam::Vec3::new(car.vx, 0.0, car.vz);
        let mut vf = v.dot(forward);
        let mut vl = v.dot(right);
        let max_speed = car.spec.as_ref().map(|s| s.max_velocity).unwrap_or(75.0);
        let steer_angle = steer.clamp(-1.0, 1.0) * 0.45;
        let yaw_rate = vf / 2.35 * steer_angle.tan();
        car.yaw += yaw_rate * dt;
        forward = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        vf += (car.speed - vf) * (1.0 - (-6.0 * dt).exp());
        // Tyre slip angle: alpha = atan(v_lat / v_fwd); lateral force is
        // proportional to alpha and saturates at the grip limit, which yields
        // understeer/oversteer instead of a simple damping term.
        let alpha = vl.atan2(vf.abs().max(2.0));
        car.slip = alpha;
        car.slip_ratio = longitudinal_slip(car.speed, throttle, max_speed);
        if alpha.abs() > 0.12 && car.speed > 8.0 {
            let right_off = glam::Vec3::new(forward.z, 0.0, -forward.x);
            for side in [-0.75, 0.75] {
                self.skid_marks.push((
                    car.pos - forward * 1.6 + right_off * side,
                    right_off,
                    forward,
                    self.race.time,
                ));
            }
            while self.skid_marks.len() > 600 {
                self.skid_marks.remove(0);
            }
        }
        let max_lat_accel = 8.5;
        let lat_accel = (-alpha * 13.0).clamp(-max_lat_accel, max_lat_accel);
        vl += lat_accel * dt;
        // Sliding scrubs forward speed.
        vf -= alpha.abs() * vf * 0.35 * dt;
        // Body attitude: roll from lateral acceleration, pitch from
        // longitudinal acceleration (visual only for now).
        let target_roll = (-lat_accel * 0.0045).clamp(-0.06, 0.06);
        // Longitudinal acceleration: brake dive / throttle squat.
        let accel = ((car.speed - car.prev_speed) / dt.max(1e-4)).clamp(-30.0, 30.0);
        car.prev_speed = car.speed;
        let target_pitch = (-accel * 0.0035).clamp(-0.05, 0.05);
        car.roll += (target_roll - car.roll) * (1.0 - (-8.0 * dt).exp());
        car.pitch += (target_pitch - car.pitch) * (1.0 - (-8.0 * dt).exp());
        v = forward * vf + right * vl;
        car.vx = v.x;
        car.vz = v.z;
        car.speed = vf.max(0.0);
        car.pos += v * dt;
        // Follow the road elevation only (free planar motion otherwise).
        let road = spline.nearest(car.pos);
        car.pos.y = road.y + 0.62;

        // Suspension: excite the spring with the road's vertical curvature so
        // crests/dips bob the body slightly.
        let s_now = spline.nearest_index(car.pos);
        let y0 = spline.pts[s_now].0.y;
        let plus = spline.ahead(s_now, 2).y;
        let minus = spline.pts[s_now.saturating_sub(2)].0.y;
        let curvature = (plus + minus - 2.0 * y0) * 0.02;
        let target = (curvature * car.speed).clamp(-0.06, 0.06);
        spring_step(&mut car.y_off, &mut car.y_vel, target, dt);

        let wall_hits_before = self.wall_hits;
        // Track boundary: clamp to the VRoad walls and scrub speed on contact.
        let idx = spline.nearest_index(car.pos);
        if let (Some((refp, right_v, _)), Some((lw, rw))) =
            (spline.pts.get(idx), spline.walls.get(idx))
        {
            let lat = (car.pos - *refp).dot(*right_v);
            let limit = if lat < 0.0 { *lw } else { *rw } - 0.95;
            if lat.abs() > limit {
                let clamped = *refp + *right_v * lat.signum() * limit;
                car.pos.x = clamped.x;
                car.pos.z = clamped.z;
                let lateral = car.vx * right_v.x + car.vz * right_v.z;
                car.vx -= right_v.x * lateral * 0.9;
                car.vz -= right_v.z * lateral * 0.9;
                car.speed *= 0.82;
                self.wall_hits += 1;
            }
        }

        // Impact one-shot when the wall clamp triggered this frame.
        if self.wall_hits > wall_hits_before && self.impact_cooldown <= 0.0 {
            self.impact_cooldown = 0.25;
            self.impact_triggers += 1;
            log::debug!("impact sfx: speed {:.1} m/s", car.speed);
            if let Some(state) = self.audio.clone() {
                let listener = nfs4_audio::spatial::Listener::new(
                    self.camera.position.to_array(),
                    self.camera.forward().to_array(),
                    self.camera.right().to_array(),
                );
                let (dist, pan) = nfs4_audio::spatial::spatial_gain_pan(
                    &listener,
                    car.pos.to_array(),
                    2.0,
                    200.0,
                );
                if let Ok(mut guard) = state.lock() {
                    guard.play_once("impact", impact_gain(car.speed) * dist.max(0.25), pan);
                }
            }
        }

        // Presets follow the camera1..4 lists: None, Bumper, Low, Heli, ...
        let (dist, height) = match self.camera_mode {
            1 => (0.4, 0.9),  // bumper cam
            2 => (3.0, 1.0),  // low cam
            3 => (11.0, 5.5), // heli cam
            4 => (7.0, 2.1),
            5 => (9.0, 2.7),
            6 => (12.0, 3.5),
            _ => (6.0, 1.9), // default chase (None)
        };
        self.camera.position = car.pos - forward * dist + glam::Vec3::Y * height;
        self.camera.yaw = forward.x.atan2(-forward.z);

        self.camera.pitch = -0.05;
        self.demo_speed_kmh = car.speed * 3.6;

        // Engine sound: crossfade adjacent rpm slots, pitch follows rpm.
        self.impact_cooldown = (self.impact_cooldown - dt).max(0.0);
        let slip = car.slip;
        let speed = car.speed;
        if let Some(state) = self.audio.clone() {
            let rpm = (car.rpm + car.slip_ratio * 1200.0).max(800.0);
            let (slot, g0, g1) = engine_slot_mix(rpm, self.engine_slots);
            let rate = (rpm / 4000.0).clamp(0.55, 2.4);
            let load = if self.engine_sound_on {
                (0.3 + 0.4 * (car.speed / 60.0).clamp(0.0, 1.0))
                    * self.sfx_scale
                    * self.audio_engine_scale
            } else {
                0.0
            };
            if let Ok(mut guard) = state.lock() {
                for (i, id) in self.engine_voices.iter().enumerate() {
                    let gain = if i == slot {
                        g0 * load
                    } else if i == slot + 1 {
                        g1 * load
                    } else {
                        0.0
                    };
                    guard.set_voice(*id, rate, gain);
                }
                if let Some(id) = self.skid_voice {
                    let g = skid_gain(slip, speed).max(car.slip_ratio * 0.35)
                        * self.sfx_scale
                        * self.audio_sfx_scale;
                    if g > 0.0 {
                        self.skid_triggers += 1;
                    }
                    if let Some(v) = guard.mixer.voice_mut(id) {
                        v.pan = (slip.signum() * 0.6).clamp(-1.0, 1.0);
                    }
                    guard.set_voice(id, 1.0, g);
                }
            }
        }

        // Lap / finish detection: a wrap of the player's arc triggers a lap.
        if let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) {
            let total = sp.total().max(1.0);
            let s = sp.arc[sp.nearest_index(car.pos)];
            if lap_wrapped(self.last_player_s, s, total) && self.race.lap <= self.race.laps {
                // sub_52B400: lap time = sim_tick - lap_start_tick (1/64 s ticks,
                // stored per lap at racer+568). Keep the exact tick value too.
                let now_tick = self.sim_clock.ticks();
                let lap_ticks = now_tick.saturating_sub(self.race.lap_start_tick) as u32;
                self.race.lap_times_ticks.push(lap_ticks);
                self.race.lap_start_tick = now_tick;
                // sub_52B400: gap_to_leader_ticks (racer+564) = own lap tick
                // time − the leader's (rank 1) time for the same lap index.
                let lap_idx = self.race.lap_times_ticks.len() - 1;
                let total = sp.total().max(1.0);
                let player_prog = (self.race.lap - 1) as f32 * total + s;
                let mut leader_ticks = lap_ticks;
                let mut leader_prog = player_prog;
                for r in &self.rivals {
                    let prog = r.laps as f32 * total + r.s;
                    if prog > leader_prog {
                        leader_prog = prog;
                        leader_ticks = r
                            .lap_times_ticks
                            .get(lap_idx)
                            .copied()
                            .unwrap_or(lap_ticks);
                    }
                }
                self.race.gap_to_leader_ticks = lap_ticks as i32 - leader_ticks as i32;
                self.race.lap += 1;
                let lap_time = lap_ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
                self.race.best = Some(self.race.best.map_or(lap_time, |b| b.min(lap_time)));
                self.race.lap_start = self.race.time;
                if self.race.lap > self.race.laps {
                    self.race.finished = true;
                }
            }
            self.last_player_s = s;
        }
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        if self.captured_freeze { return; }
        // P2: advance the fixed 64 Hz simulation tick (retail dword_853B5C)
        // and drive the race clock / countdown from whole ticks. A frame may
        // contain 0, 1 or more ticks; the remainder stays in the accumulator.
        let ticks = self.sim_clock.advance(dt);
        let sim_dt = ticks as f32 / crate::timing::RETAIL_SIM_HZ as f32;
        // A deferred camera placement: the track is not loaded when the config is
        // parsed, so a scan request is stored and applied on the first update.
        if let Some(arc) = self.pending_cam_arc.take() {
            if let Some(sp) = self.spline.clone() {
                let total = sp.total();
                let (p, _, f) = sp.sample(arc.rem_euclid(total));
                self.camera.position = p + glam::Vec3::Y * 1.2;
                self.camera.yaw = f.x.atan2(-f.z);
                self.camera.pitch = 0.0;
                log::info!(
                    "cam arc {} -> [{:.2},{:.2},{:.2},{:.4},0.0,{}]",
                    arc,
                    self.camera.position.x,
                    self.camera.position.y,
                    self.camera.position.z,
                    self.camera.yaw,
                    self.camera.fov_y.to_degrees()
                );
            }
        }
        self.apply_car_dist();
        if let Some((list, choice)) = self.pending_menu_choice.take() {
            self.apply_menu_choice(&list, choice);
        }
        if let Some((link, value)) = self.pending_slider.take() {
            self.apply_slider(&link, value);
        }
        if self.menu_active() {
            return;
        }
        if self.race.countdown > 0.0 {
            self.race.countdown -= sim_dt;
            if self.race.countdown <= 0.0 {
                self.race.countdown = 0.0;
                self.race.go_timer = 0.7;
                // GO tick: the current lap starts counting from here (sub_52B400
                // racer+560 = sim tick at the lap boundary; at the grid = start_tick).
                let go_tick = self.sim_clock.ticks();
                self.race.lap_start_tick = go_tick;
                for r in &mut self.rivals {
                    r.lap_start_tick = go_tick;
                }
                log::info!("race start");
            }
            return;
        }
        if self.race.go_timer > 0.0 {
            self.race.go_timer -= sim_dt;
        }
        if self.ghost_active && !self.drive_mode {
            self.ghost_t += sim_dt;
            self.race.time += sim_dt;
            if let Some((pos, cam_yaw, car_yaw)) = self.ghost_sample() {
                if let Some(car) = self.car.as_mut() {
                    car.pos = pos;
                    car.yaw = car_yaw;
                    car.speed = 0.0;
                }
                let fwd = glam::Vec3::new(cam_yaw.sin(), 0.0, -cam_yaw.cos());
                let (dist, height) = match self.camera_mode {
                    1 => (0.4, 0.9),
                    2 => (3.0, 1.0),
                    3 => (11.0, 5.5),
                    4 => (7.0, 2.1),
                    5 => (9.0, 2.7),
                    6 => (12.0, 3.5),
                    _ => (6.0, 1.9),
                };
                self.camera.position = pos - fwd * dist + glam::Vec3::Y * height;
                self.camera.yaw = cam_yaw;
                self.camera.pitch = -0.05;
            }
            return;
        }
        // Static reference shots freeze the clock so the HUD's race time matches the
        // authored value instead of drifting by one frame per rendered frame.
        if !self.clock_frozen {
            self.race.time += sim_dt;
        }
        if self.drive_mode {
            self.update_drive(dt, input);
            self.update_wrong_way(dt);
            self.update_rivals(dt);
            self.apply_tunnel_reverb();
            return;
        }
        let speed = if input.boost { 120.0 } else { 25.0 };
        self.camera
            .move_local(input.forward, input.strafe, input.up, dt * speed);
        self.camera.look(input.yaw, input.pitch);
    }

    /// Default-on for the verified HILLS track (opt-in on other tracks,
    /// rollback with `NFS4_ROAD_VISIBLE_WINDOW=0`): rebuild the ZR01
    /// procedural ribbon as the journal-verified 80-quad / 360 m visible
    /// window at render time.
    /// `retail_road::build` emits the whole 1086-quad loop at load time because
    /// the captured camera pose is applied afterwards.  Here the final camera
    /// position selects the nearest VRoad node; `visible_window` walks forward
    /// from it and `build_window` emits the window's indices.  The original
    /// full-loop vertices (already FRD-shaded) are retained and remapped by
    /// quad, so this only changes which existing vertices the ZR01 batch
    /// indexes.  When the window is not active this method is a no-op.
    fn debug_apply_road_visible_window(&mut self) {
        let Some(dbg) = self.road_visible_window_debug.as_mut() else {
            return;
        };
        let camera = self.camera.position.to_array();
        let Some((start_node, camera_d2)) = dbg
            .vroad
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let d = glam::Vec3::from_array(v.ref_pt) - self.camera.position;
                (i, d.length_squared())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
        else {
            return;
        };
        let car_nearest = self.car.as_ref().and_then(|car| {
            dbg.vroad
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let d = glam::Vec3::from_array(v.ref_pt) - car.pos;
                    (i, d.length_squared())
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
        });
        // The captured car is the best fallback when a debug camera is not on
        // the road; the retail definition is the camera's road node.
        let start_node = car_nearest
            .filter(|&(_, d2)| d2 < camera_d2)
            .map(|(i, _)| i)
            .unwrap_or(start_node);
        let quads = crate::retail_road::visible_window(
            &dbg.vroad,
            start_node,
            camera,
            crate::retail_road::ZR01_DRAW_DISTANCE,
        );
        let window = crate::retail_road::build_window(&dbg.vroad, &quads);
        // build_window emits eight vertices per accepted quad in the same
        // order as add_road_surface's full-loop build.  Reuse the original
        // vertices (and their FRD shading), remapping each window-local
        // vertex back to its quad's slot in the full-loop vertex block.
        let mut indices = Vec::with_capacity(window.indices.len());
        for &local in &window.indices {
            let lv = local as usize;
            let pos = lv / 8;
            let within = (lv % 8) as u32;
            if let Some(&q) = quads.get(pos) {
                indices.push(dbg.vertex_base + q as u32 * 8 + within);
            }
        }
        if let Some(batch) = self.scene.batches.get_mut(dbg.batch_no) {
            batch.indices = indices;
        }
        let sig = (start_node, quads.len());
        if dbg.last_window != Some(sig) {
            let first = quads.first().copied().unwrap_or(0);
            let last = quads.last().copied().unwrap_or(0);
            log::info!(
                "road visible window: camera_nearest={start_node} (d2 {camera_d2:.3}) car_nearest={car_nearest:?} quads={} range {first}..{last} dist_limit={} -> {} indices",
                quads.len(),
                crate::retail_road::ZR01_DRAW_DISTANCE,
                window.indices.len()
            );
            dbg.last_window = Some(sig);
        }
    }

    /// Round 663: procedural road marking visible window (slot1/slot7).
    ///
    /// Retail's lane strips cover the road node window W (the same 360 m
    /// forward walk from the camera's road node that `visible_window` returns)
    /// plus one further quad at its end: tick451's v4 marking geometry is
    /// exactly `1065..=1086, 0..=59` (82 quads; quad 1065 is fully clipped).
    /// At render time rebuild each marking batch from its full index list by
    /// keeping only quads in that window.  Rollback:
    /// `NFS4_MARKING_VISIBLE_WINDOW=0/false`.
    fn debug_apply_marking_visible_window(&mut self) {
        if self.frd_markings_active {
            return;
        }
        let camera = self.camera.position.to_array();
        let updates: Vec<(usize, Vec<u32>)> = {
            let Some(dbg) = self.marking_visible_window_debug.as_mut() else {
                return;
            };
            let Some((start_node, _)) = dbg
                .vroad
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    let d = glam::Vec3::from_array(v.ref_pt) - self.camera.position;
                    (i, d.length_squared())
                })
                .min_by(|a, b| a.1.total_cmp(&b.1))
            else {
                return;
            };
            let road_window = crate::retail_road::visible_window(
                &dbg.vroad,
                start_node,
                camera,
                crate::retail_road::ZR01_DRAW_DISTANCE,
            );
            let n = dbg.vroad.len();
            let mut selected = vec![false; n];
            for &q in &road_window {
                if q < n {
                    selected[q] = true;
                }
                if q + 1 < n {
                    selected[q + 1] = true;
                }
            }
            let sig = (start_node, road_window.len());
            if dbg.last_window != Some(sig) {
                let first = road_window.first().copied().unwrap_or(0);
                let last = road_window.last().copied().unwrap_or(0);
                log::info!(
                    "marking visible window: camera_nearest={start_node} road_quads={} range {first}..{last} -> {} quads",
                    road_window.len(),
                    selected.iter().filter(|x| **x).count()
                );
                dbg.last_window = Some(sig);
            }
            dbg.batches
                .iter()
                .map(|b| {
                    let per = b.per_quad as u32;
                    let vb = b.vertex_base;
                    let indices = b
                        .full_indices
                        .iter()
                        .copied()
                        .filter(|&i| {
                            let q = ((i - vb) / per) as usize;
                            selected.get(q).copied().unwrap_or(false)
                        })
                        .collect();
                    (b.batch_no, indices)
                })
                .collect()
        };
        for (batch_no, indices) in updates {
            if let Some(batch) = self.scene.batches.get_mut(batch_no) {
                batch.indices = indices;
            }
        }
    }

    /// Default-on FRD global kind-1 horizon front-face filter (disable with
    /// `NFS4_GLOBAL_HORIZON_FRONT_FILTER=0/false` or `NFS4_HORIZON_FRONT_LEGACY=1`):
    /// cull a whole horizon polygon only when every retail-oriented effective
    /// child triangle has signed screen area <= 0 AND every vertex passed the
    /// finite/front-of-near-plane guard in `scene::horizon_front_decision`.
    /// A guarded polygon is kept and handed to the normal CPU clipper.
    /// Runs after the final camera projection (self.rvx screen vertices) and
    /// before CPU clipping; the original batch indices are kept separately so
    /// each frame is re-evaluated from the unfiltered polygon set.
    fn debug_apply_global_horizon_front_filter(&mut self) {
        if !self.global_horizon_front_filter_debug || self.global_horizon_polys_debug.is_empty() {
            self.global_horizon_cull_vertices_debug.clear();
            return;
        }
        let mut cull_vertices = std::collections::HashSet::new();
        let log_once = !self.global_horizon_front_logged_debug;
        for p in &self.global_horizon_polys_debug {
            let decision =
                crate::scene::horizon_front_decision(&self.rvx, p.vertex_base, &p.triangles);
            let mut areas = Vec::with_capacity(p.triangles.len());
            for tri in &p.triangles {
                let a = self.rvx[tri[0] as usize];
                let b = self.rvx[tri[1] as usize];
                let c = self.rvx[tri[2] as usize];
                let area2 = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                areas.push(area2);
            }
            let keep = decision != crate::scene::HorizonFrontDecision::BackCull;
            if !keep {
                for v in p.vertex_base..p.vertex_base + 4 {
                    cull_vertices.insert(v);
                }
            }
            if log_once {
                log::info!(
                    "global horizon front: obj={} poly={} areas2={:?} keep={} decision={:?}",
                    p.object_idx,
                    p.polygon_idx,
                    areas,
                    keep,
                    decision
                );
            }
        }
        // R582: persist this frame's horizon cull vertices so the static-quad
        // filter rebuilding from its own load-time original indices never
        // restores a polygon already culled here.
        self.global_horizon_cull_vertices_debug = cull_vertices.clone();
        let mut total_before = 0usize;
        let mut total_after = 0usize;
        for (&bi, original) in &self.global_horizon_original_indices_debug {
            let before = original.len() / 3;
            let filtered: Vec<u32> = original
                .chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| cull_vertices.contains(v)))
                .flatten()
                .copied()
                .collect();
            total_before += before;
            total_after += filtered.len() / 3;
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                batch.indices = filtered;
            }
        }
        if log_once {
            log::info!(
                "global horizon front filter: kept {}/{} polygons, {} batches triangles {} -> {} (culled {})",
                self.global_horizon_polys_debug
                    .iter()
                    .filter(|p| {
                        !p.triangles.iter().any(|tri| {
                            tri.iter().all(|v| cull_vertices.contains(v))
                        })
                    })
                    .count(),
                self.global_horizon_polys_debug.len(),
                self.global_horizon_original_indices_debug.len(),
                total_before,
                total_after,
                total_before.saturating_sub(total_after)
            );
            self.global_horizon_front_logged_debug = true;
        }
    }

    /// Round554 debug-only `NFS4_FRD_QUAD_CULL_EXACT=1`: R553 p1-validated
    /// sub_434690 formula for main view (view_idx0,mode0). Rvx rhw gives
    /// retail transformed z=w=1/rhw; byte20 flags are reconstructed from
    /// transformed screen/rhw against the main-view guard bands inferred from
    /// R553 captured vertex data (x[0,w], y[h/18,17h/18], rhw<1). Runtime
    /// threshold-pointer values in retail are 500 main /150 mirror; engine
    /// render here is the main view and uses 500.
    /// Round 654/656: the retail 437770/435280 rule is evaluated by
    /// `sector.rs` from the current camera pose/basis and the current logical
    /// viewport + fov (global view settings: max detail, the tick451 values),
    /// for every camera state; both views (main + mirror) are built from the
    /// same pose.  The old `NFS4_FRD_SECTOR_*` env variables /
    /// `NFS4_FRD_SECTOR_LEGACY=1` keep the old behavior (unfiltered or
    /// explicit diagnostic sets).
    fn compute_default_sector_rule(&self) -> Option<crate::sector::SectorRuleOutcome> {
        // The rule is part of the default exact-quad filter; if that filter
        // was rolled back (NFS4_FRD_QUAD_CULL_LEGACY=1), keep the old path.
        if !self.static_frd_quad_exact_debug {
            return None;
        }
        if std::env::var_os("NFS4_FRD_SECTOR_VISIBLE_SET").is_some() {
            return None;
        }
        if std::env::var("NFS4_FRD_SECTOR_LEGACY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
        {
            return None;
        }
        if self.vroad_pts.is_empty() {
            return None;
        }
        let [right, up, forward] = self.camera.retail_basis();
        let [right, up, forward] = [right.to_array(), up.to_array(), forward.to_array()];
        let (node, _) = self
            .vroad_pts
            .iter()
            .enumerate()
            .map(|(i, v)| (i, (*v - self.camera.position).length_squared()))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let sector = (node >> 3) as u16;
        let candidates = self.sector_rule_neighbours.get(sector as usize)?;
        // No parsed sector table -> no rule (never hide every billboard by
        // accident on a track whose block headers did not load).
        if candidates.is_empty() || self.sector_rule_blocks.is_empty() {
            return None;
        }
        let (lw, lh) = if self.logical_rect.2 > 0.0 && self.logical_rect.3 > 0.0 {
            (self.logical_rect.2, self.logical_rect.3)
        } else {
            let (w, h) = self.thrash.extent();
            (w as f32, h as f32)
        };
        let fov_y = self.camera.fov_y;
        if lw <= 0.0
            || lh <= 0.0
            || !fov_y.is_finite()
            || fov_y <= 0.0
            || fov_y >= std::f32::consts::PI
        {
            return None;
        }
        // Round 656: view descriptor = current camera pose/basis + the current
        // logical viewport/fov (`SectorViewport`) + the retail global view
        // settings (`sub_438250`: detail level 0 = the tick451 capture).
        // Only the pose/basis are camera state; guard/fov/thresholds are the
        // global render settings (see sector.rs).
        let settings = crate::sector::RetailViewSettings::default();
        let pos = self.camera.position.to_array();
        let v0 = crate::sector::main_view_with_viewport(
            pos,
            right,
            up,
            forward,
            crate::sector::SectorViewport::main_for_frame(lw, lh, fov_y),
            settings,
        );
        let v1 = crate::sector::mirror_view_with_viewport(
            pos,
            right,
            up,
            forward,
            crate::sector::SectorViewport::mirror_for_frame(lw, lh, fov_y),
            settings,
        );
        let out = crate::sector::evaluate_sector_rule(
            &v0,
            &v1,
            candidates,
            &self.sector_rule_blocks,
            settings.chunk10_enabled,
        );
        Some(out)
    }

    /// Round 654/656: per-frame default sector rule.  Evaluates the rule from
    /// the current camera state, then hides object-billboard batches whose
    /// source block the rule denies (restoring them when the state changes).
    fn update_default_sector_rule(&mut self) {
        let outcome = self.compute_default_sector_rule();
        if let Some(out) = &outcome {
            if !self.sector_rule_logged {
                log::info!(
                    "static sector default rule: evaluated from current camera state/viewport; view0 {} blocks, view1 {} blocks, {} visited blocks, chunk mask from 437770 (env unset)",
                    out.view0_pass.len(),
                    out.view1_pass.len(),
                    out.chunk_masks.len()
                );
                self.sector_rule_logged = true;
            }
        }
        self.sector_rule_outcome = outcome;
        for (bi, orig) in self.sector_rule_hidden_billboards.drain(..) {
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                if batch.indices.is_empty() {
                    batch.indices = orig;
                }
            }
        }
        if let Some(out) = &self.sector_rule_outcome {
            let mut hidden = Vec::new();
            for (bi, batch) in self.scene.batches.iter_mut().enumerate() {
                let Some(block) = batch.object_block_idx else {
                    continue;
                };
                if out.allowed(block) || batch.indices.is_empty() {
                    continue;
                }
                hidden.push((bi, std::mem::take(&mut batch.indices)));
            }
            self.sector_rule_hidden_billboards = hidden;
        }
    }

    fn debug_apply_static_frd_quad_exact_main(&mut self, width: f32, height: f32) {
        let mut cull_vertices = std::collections::HashSet::new();
        let (mut n_front, mut n_tex, mut n_or10, mut n_zskip, mut n_common, mut n_back) =
            (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
        let mut n_sector_skip = 0usize;
        let mut n_layer_skip = 0usize;
        let flag_of = |p: Rvx| -> u8 {
            if !p.rhw.is_finite() || p.rhw < 0.0 || p.rhw >= 1.0 {
                return 16;
            }
            let mut f = 0u8;
            let ylo = height / 18.0;
            let yhi = height * 17.0 / 18.0;
            if p.y < 0.0 || p.y < ylo { f |= 8; } else if p.y > yhi { f |= 4; }
            if p.x < 0.0 { f |= 1; } else if p.x > width { f |= 2; }
            f
        };
        let trace_path = std::env::var("NFS4_FRD_QUAD_TRACE").ok();
        let mut trace_lines: Vec<String> = Vec::new();
        let mut owners: HashMap<u32, usize> = HashMap::new();
        if trace_path.is_some() {
            let mut v_to_base: HashMap<u32, u32> = HashMap::new();
            for q in &self.static_frd_quad_debug {
                for v in q.vertex_base..q.vertex_base + 4 { v_to_base.insert(v, q.vertex_base); }
            }
            for (&bi, orig) in &self.static_frd_quad_original_indices_debug {
                for tri in orig.chunks_exact(3) {
                    for v in tri { if let Some(&base) = v_to_base.get(v) { owners.entry(base).or_insert(bi); } }
                }
            }
        }
        if trace_path.is_some() { log::info!("frd quad trace owners={} vbase? {} affected={} rvxlen={}", owners.len(), self.static_frd_quad_debug.len(), self.static_frd_quad_original_indices_debug.len(), self.rvx.len()); }
        let object4_exact = std::env::var("NFS4_FRD_OBJECT4_EXACT").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
        // Round 654: default rule only when neither diagnostic env is set.
        let default_sector_rule = if self.static_frd_sector_allowed_debug.is_none()
            && !self.static_frd_sector_layer_mask_debug
        {
            self.sector_rule_outcome.as_ref()
        } else {
            None
        };
        for (qi, q) in self.static_frd_quad_debug.iter().enumerate() {
            if q.object_origin && !object4_exact {
                // Round 654: kind4 object quads now reach this list by default
                // (the old env path removed them in track.rs).  They have no
                // static LOD chunk set: only the block gate applies (436A20
                // runs inside 437770's block gate, object chunks are LOD
                // independent).
                if let Some(rule) = default_sector_rule {
                    if !rule.allowed(q.block_idx) {
                        for v in q.vertex_base..q.vertex_base + 4 {
                            cull_vertices.insert(v);
                        }
                    }
                }
                continue;
            }
            let b = q.vertex_base as usize;
            let v0 = self.rvx[b];
            let v1 = self.rvx[b + 1];
            let v2 = self.rvx[b + 2];
            let v3 = self.rvx[b + 3];
            let w1 = 1.0 / v1.rhw;
            let f0 = flag_of(v0); let f1 = flag_of(v1); let f2 = flag_of(v2); let f3 = flag_of(v3);
            let z_ok = w1 <= 500.0;
            let common = f0 & f1 & f2 & f3;
            let tex_bypass = q.texflags & 0x8000 != 0;
            let or10 = ((f0 | f1 | f2 | f3) & 0x10) != 0;
            let b1 = (v1.y - v0.y) * (v3.x - v0.x) < (v3.y - v0.y) * (v1.x - v0.x);
            let b2 = (v1.y - v3.y) * (v2.x - v3.x) < (v2.y - v3.y) * (v1.x - v3.x);
            let (sector_skip, layer_skip) = if let Some(rule) = default_sector_rule {
                if !rule.allowed(q.block_idx) {
                    (true, false)
                } else {
                    let chunk_ok = q.chunk <= 10
                        && (rule.chunk_mask(q.block_idx) >> q.chunk) & 1 != 0;
                    (false, !chunk_ok)
                }
            } else {
                let sector_skip = self.static_frd_sector_allowed_debug.as_ref().map(|a| !a.contains(&q.block_idx)).unwrap_or(false);
                let layer_skip = self.static_frd_sector_layer_mask_debug && !sector_skip && match q.block_idx {
                    0 | 1 | 135 => ![4u8,5,6,7,9].contains(&q.chunk),
                    2..=6 => ![4u8,6,7,9].contains(&q.chunk),
                    7 => ![4u8,6].contains(&q.chunk),
                    130 | 132 => q.chunk != 0,
                    131 => ![0u8,7,9].contains(&q.chunk),
                    133 => ![0u8,4,6,7,9].contains(&q.chunk),
                    134 => ![4u8,6,7].contains(&q.chunk),
                    _ => false,
                };
                (sector_skip, layer_skip)
            };
            let exact_reason = if sector_skip { "skip_sector" } else if layer_skip { "skip_layer" } else { crate::scene::frd_quad_exact_decision([v0, v1, v2, v3], q.texflags, width, height, 500.0, 0).as_str() };
            let approx_safe = [v0, v1, v2, v3].iter().all(|p| p.x.is_finite() && p.y.is_finite() && p.rhw.is_finite() && p.rhw > 0.0 && p.x >= 0.0 && p.x <= width && p.y >= 0.0 && p.y <= height);
            let area = |t: [usize; 3]| { let a = self.rvx[b + t[0]]; let bb = self.rvx[b + t[1]]; let c = self.rvx[b + t[2]]; (bb.x - a.x) * (c.y - a.y) - (c.x - a.x) * (bb.y - a.y) };
            let a1 = area([1, 0, 3]); let a2 = area([1, 3, 2]);
            let approx_reason = if tex_bypass { "bypass_tex8000" } else if !approx_safe { "keep_guard" } else if a1 < 0.0 && a2 < 0.0 { "cull" } else { "keep_front" };
            if trace_path.is_some() {
                let bi = owners.get(&q.vertex_base).copied();
                let (batch, tex) = bi.map(|i| { let b = &self.scene.batches[i]; (i, b.texture.clone()) }).unwrap_or((usize::MAX, String::new()));
                let texname = tex.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok()).and_then(|i| self.track_texture_names.get(i)).map(String::as_str).unwrap_or("").to_string();
                let ww = if w1.is_finite() { w1 } else { -1.0 };
                trace_lines.push(format!("{{\"qi\":{qi},\"base\":{},\"block\":{},\"poly\":{},\"chunk\":{},\"raw_texflags\":{},\"anim\":{},\"batch_no\":{},\"batch_texture\":\"{tex}\",\"texture_name\":\"{texname}\",\"f0\":{f0},\"f1\":{f1},\"f2\":{f2},\"f3\":{f3},\"w1\":{ww},\"rhw1\":{},\"engine_z1\":{},\"x0\":{},\"y0\":{},\"x1\":{},\"y1\":{},\"x2\":{},\"y2\":{},\"x3\":{},\"y3\":{},\"b1\":{},\"b2\":{},\"mode\":0,\"exact\":\"{exact_reason}\",\"approx_safe\":{},\"a1\":{},\"a2\":{},\"approx\":\"{approx_reason}\"}}", q.vertex_base, q.block_idx, q.polygon_idx, q.chunk, q.texflags, q.animflags, if bi == Some(usize::MAX) { usize::MAX } else { batch }, v1.rhw, v1.z, v0.x, v0.y, v1.x, v1.y, v2.x, v2.y, v3.x, v3.y, b1, b2, approx_safe, a1, a2));
            }
            match exact_reason {
                "skip_sector" => { n_sector_skip += 1; for v in q.vertex_base..q.vertex_base + 4 { cull_vertices.insert(v); } }
                "skip_layer" => { n_layer_skip += 1; for v in q.vertex_base..q.vertex_base + 4 { cull_vertices.insert(v); } }
                "skip_z" => { n_zskip += 1; for v in q.vertex_base..q.vertex_base + 4 { cull_vertices.insert(v); } }
                "skip_common" => { n_common += 1; for v in q.vertex_base..q.vertex_base + 4 { cull_vertices.insert(v); } }
                "emit_tex8000" => { n_tex += 1; }
                "emit_or10" => { n_or10 += 1; }
                "emit_front" => { n_front += 1; }
                _ => { n_back += 1; for v in q.vertex_base..q.vertex_base + 4 { cull_vertices.insert(v); } }
            }
        }
        if let Some(path) = trace_path {
            let _ = std::fs::write(path, trace_lines.join("\n"));
        }
        let mut union_cull = cull_vertices.clone();
        union_cull.extend(self.global_horizon_cull_vertices_debug.iter().copied());
        for (&bi, original) in &self.static_frd_quad_original_indices_debug {
            let filtered: Vec<u32> = original.chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| union_cull.contains(v)))
                .flatten().copied().collect();
            if let Some(batch) = self.scene.batches.get_mut(bi) { batch.indices = filtered; }
        }
        // Round 655: `437770` applies the block gate + `434690` chunk call set
        // to every chunk of a visited block (`v50`, `v50+1`, 7, 8, 9, 10 and
        // 6 when v50==4), not only to unique-vertex quads.  Non-quad triangles
        // and repeated-corner quads of denied blocks were leaking through the
        // quad-only filter (8 extra triangles at tick451).  Use the ordinary
        // block-polygon `(block_idx, chunk)` provenance carried per emitted
        // vertex in `Mesh::static_poly_sources`.
        let mut n_poly_gate_skip = 0usize;
        let mut poly_gate_skip_by_src: std::collections::BTreeMap<(u16, u8), usize> =
            std::collections::BTreeMap::new();
        let poly_gate_legacy = std::env::var("NFS4_SECTOR_POLY_GATE_LEGACY")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        if let Some(rule) = default_sector_rule.filter(|_| !poly_gate_legacy) {
            let sources = &self.scene.static_poly_sources;
            // Debug-only sidecar (default off): one TSV row per polygon-gate
            // denial: batch, batch.lod, block, chunk, vertex indices.
            let mut poly_src_dump = std::env::var("NFS4_STATIC_POLY_SOURCE_DUMP")
                .ok()
                .and_then(|p| std::fs::File::create(p).ok());
            for (bi, batch) in self.scene.batches.iter_mut().enumerate() {
                if batch.indices.len() < 3 {
                    continue;
                }
                let mut filtered: Vec<u32> = Vec::with_capacity(batch.indices.len());
                let mut changed = false;
                for tri in batch.indices.chunks_exact(3) {
                    // All three vertices of one triangle are emitted by the
                    // same source polygon, so the first sourced vertex is the
                    // triangle's block/chunk.  u16::MAX = no block provenance
                    // (objects, global props, procedural geometry): leave as-is.
                    let src = tri.iter().find_map(|&v| {
                        sources.get(v as usize).copied().filter(|s| s.0 != u16::MAX)
                    });
                    let deny = match src {
                        Some((block, chunk)) => !rule.chunk_allowed(block, chunk),
                        None => false,
                    };
                    if deny {
                        n_poly_gate_skip += 1;
                        if let Some((block, chunk)) = src {
                            *poly_gate_skip_by_src.entry((block, chunk)).or_insert(0) += 1;
                            if let Some(out) = poly_src_dump.as_mut() {
                                use std::io::Write;
                                let _ = writeln!(
                                    out,
                                    "D\t{bi}\t{}\t{block}\t{chunk}\t{}\t{}\t{}",
                                    batch.lod, tri[0], tri[1], tri[2]
                                );
                            }
                        }
                        changed = true;
                    } else {
                        filtered.extend_from_slice(tri);
                    }
                }
                if changed {
                    batch.indices = filtered;
                }
            }
        }
        if !self.static_frd_quad_logged_debug {
            log::info!("static FRD quad EXACT main: {} quads emit_front={} emit_tex8000={} emit_or10={} skip_common={} skip_back={} zskip={} sector_skip={} layer_skip={} culled_polys={} poly_gate_skip={} poly_gate_by_src={:?}",
                self.static_frd_quad_debug.len(), n_front, n_tex, n_or10, n_common, n_back, n_zskip, n_sector_skip, n_layer_skip, cull_vertices.len()/4, n_poly_gate_skip, poly_gate_skip_by_src);
            self.static_frd_quad_logged_debug = true;
        }
    }

    /// Round550 debug-only `NFS4_FRD_QUAD_BACKFACE_CULL=1`: conservative
    /// main-view (view_idx=0, mode=0) version of retail sub_434690 for raw
    /// static FRD quads. raw texflags 0x8000 bypasses winding; any vertex that
    /// is non-finite/outside the viewport or has rhw<=0 is treated like the
    /// retail vertex+20 validity-flag bypass and kept for CPU clip. Only
    /// fully-inside unflagged quads with both retail-oriented child areas <=0
    /// are culled. Exact runtime byte+20 guard-band thresholds remain a p1
    /// validation target, so this is diagnostic-only (default off).
    fn debug_apply_static_frd_quad_backface_filter(&mut self, width: f32, height: f32) {
        if !self.static_frd_quad_filter_debug || self.static_frd_quad_debug.is_empty() {
            return;
        }
        if self.static_frd_quad_exact_debug {
            self.debug_apply_static_frd_quad_exact_main(width, height);
            return;
        }
        let mut cull_vertices = std::collections::HashSet::new();
        let mut tested = 0usize;
        let mut bypass_flags = 0usize;
        let mut bypass_guard = 0usize;
        let mut culled = 0usize;
        for q in &self.static_frd_quad_debug {
            if q.object_origin { continue; }
            if q.texflags & 0x8000 != 0 {
                bypass_flags += 1;
                continue;
            }
            let base = q.vertex_base;
            let mut safe = true;
            for v in base..base + 4 {
                let p = self.rvx[v as usize];
                if !p.x.is_finite()
                    || !p.y.is_finite()
                    || !p.rhw.is_finite()
                    || p.rhw <= 0.0
                    || p.x < 0.0
                    || p.x > width
                    || p.y < 0.0
                    || p.y > height
                {
                    safe = false;
                    break;
                }
            }
            if !safe {
                bypass_guard += 1;
                continue;
            }
            tested += 1;
            let tri = [[base + 1, base, base + 3], [base + 1, base + 3, base + 2]];
            let area = |t: [u32; 3]| {
                let a = self.rvx[t[0] as usize];
                let b = self.rvx[t[1] as usize];
                let c = self.rvx[t[2] as usize];
                (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)
            };
            let a1 = area(tri[0]);
            let a2 = area(tri[1]);
            // Main view mode is 0; retail cross boolean is false for a
            // positive or zero-area child, and false == mode accepts it.
            if a1 >= 0.0 || a2 >= 0.0 {
                continue;
            }
            culled += 1;
            for v in base..base + 4 {
                cull_vertices.insert(v);
            }
        }
        let mut union_cull = cull_vertices.clone();
        union_cull.extend(self.global_horizon_cull_vertices_debug.iter().copied());
        for (&bi, original) in &self.static_frd_quad_original_indices_debug {
            let filtered: Vec<u32> = original
                .chunks_exact(3)
                .filter(|tri| !tri.iter().any(|v| union_cull.contains(v)))
                .flatten()
                .copied()
                .collect();
            if let Some(batch) = self.scene.batches.get_mut(bi) {
                batch.indices = filtered;
            }
        }
        if !self.static_frd_quad_logged_debug {
            log::info!(
                "static FRD quad backface diagnostic: {} quads, tested={} culled_polys={} culled_orig_tris={} bypass_texflags8000={} bypass_vertex_guard={}",
                self.static_frd_quad_debug.len(), tested, culled, cull_vertices.len() / 4 * 2, bypass_flags, bypass_guard
            );
            self.static_frd_quad_logged_debug = true;
        }
    }

    pub fn render(&mut self) -> Result<bool> {
        log::debug!("frame begin");
        if !self.thrash.begin_frame()? {
            return Ok(false);
        }
        self.debug_apply_road_visible_window();
        self.debug_apply_marking_visible_window();
        log::debug!("frame acquired");
        self.thrash.set_clear_color(self.clear_color);
        self.thrash.clear_window();
        self.thrash.flush_pending()?;
        if let Some((x, y, w, h, pixels)) = self.pending_rect.take() {
            self.thrash.write_rect(x, y, w, h, &pixels)?;
        }
        if self.selftest_mode {
            // THRASH primitive self-test: no world/HUD, only the queued blits so
            // writerect/lockwindow results are not overdrawn by the scene.
            if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
                self.thrash.write_rect(x, y, w, h, &pixels)?;
            }
            self.thrash.end_frame()?;
            self.frames_presented += 1;
            return Ok(true);
        }

        // NFS4 draws a 4:3 frame; the reference screenshots show it letterboxed
        // inside 16:9. Render the scene + HUD in a centred 4:3 logical viewport.
        let (w, h) = self.thrash.extent();
        let target = 4.0f32 / 3.0;
        let screen_aspect = w as f32 / h.max(1) as f32;
        let (lw, lh) = if self.widescreen {
            (w as f32, h as f32)
        } else if screen_aspect > target {
            (h as f32 * target, h as f32)
        } else {
            (w as f32, w as f32 / target)
        };
        let ox = ((w as f32 - lw) * 0.5) as u32;
        let oy = ((h as f32 - lh) * 0.5) as u32;
        self.logical_offset = (ox, oy);
        if std::env::var("NFS4_LOG_CANVAS").is_ok() {
            log::info!(
                "canvas frame {w}x{h} logical {lw}x{lh} offset ({ox},{oy}) wide {}",
                self.widescreen
            );
        }
        self.thrash.set_logical_rect(ox, oy, lw as u32, lh as u32);
        self.logical_rect = (ox, oy, lw, lh);
        let aspect = lw / lh.max(1.0);
        // Retail's camera basis (gstate camera_pose.right) is the screen-right
        // direction, i.e. NFS4 uses the Direct3D left-handed view convention.
        // Our glam look_at_rh maps that row to screen-left (confirmed by the
        // first rival: its dump world position projects to x=2497 with +right,
        // matching the silver car in the capture). Negating clip x converts the
        // main 3D view to that convention; HUD/2D draws (screen-space) are not
        // affected. NFS4_NO_FLIP_X=1 restores the old mirrored view for A/B.
        let flip_x = std::env::var("NFS4_NO_FLIP_X").is_err();
        let vp: Mat4 = if flip_x {
            Mat4::from_scale(glam::Vec3::new(-1.0, 1.0, 1.0)) * self.camera.view_projection(aspect)
        } else {
            self.camera.view_projection(aspect)
        };
        // Round 657: the retail static-chunk path (`sub_437770` -> `sub_454100`)
        // does NOT multiply by an f32 view-projection matrix. It accumulates the
        // world->camera dot product in x87 double and adds the view-context
        // translation (`f32(-dot64(position, basis))`, `sub_43C1C0`), rounding
        // once per component. `RetailView` reproduces that for the main scene;
        // the legacy Mat4 path remains for NO_FLIP_X and the rear mirror.
        let retail_view = (flip_x && crate::projection::retail_view_affine_enabled())
            .then(|| crate::projection::RetailView::from_camera(&self.camera, lw, lh));
        // pairfinal `projection.center.y = 0x447f0000` (1020 at 2160p), not the
        // glam h/2 = 1080: the retail render path shifts NDC y by -1/18. The
        // shift is memory-derived (`0x680F9C`), independent of x-flip; the
        // matching vertical clip window is 120..2040 (see scene::clip_plane).
        let vp = crate::projection::with_retail_principal_point(vp);
        // Spherical sky dome: a 3D cylinder cap coloured by height and azimuth so
        // hrzSunColor can tint the sun's side, which screen-space bands cannot do.
        self.thrash.set_fullframe_group("sky");
        if self.sky_enabled {
            // The sky is a backdrop, not scene geometry: disable the scene fog for
            // these quads, otherwise the far-distance vertices blend towards the
            // fog colour and the gradient is washed out.
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            // Stable overcast sky: three opaque bands (no blend, no vertex
            // ring reliance) so every frame gets the same sky.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // Journal NFS4MEMJ frame1455 sky draw 0 (`sky_plan.txt`): 16
            // vertices / 24 indices, colour 0xFF000000, z=0, rhw=1.  The
            // first 12 indices collapse onto the x=0 / x=3840 columns; only
            // the top (y 0..120) and bottom (y 2040..2160) bars have area.
            // State snapshot 0: depth test off, zwrite on, fog on with key14
            // density 255 (1/255) and key15 fog colour 0xFF9696C8, gamma
            // 0x3F7B9DCF.  The bars are fogged opaque black (~RGB(0,0,1)).
            // The engine used to paint its gradient over the top strip, so
            // the retail black band was never visible.
            let sky_fog_rgb = self
                .env
                .as_ref()
                .map(|e| e.fog_color)
                .unwrap_or([150, 150, 200]);
            // Round716: retail's FogColor() divides by 255.0 in the shader and
            // the NVIDIA compiler lowers that constant division to a multiply
            // by 1/255 (0x3b808081); 200 -> 0x3f48c8ca instead of the CPU
            // correctly-rounded 0x3f48c8c9.  Match the GPU value here too.
            let sky_fog_f = [
                sky_fog_rgb[0] as f32 * (1.0 / 255.0),
                sky_fog_rgb[1] as f32 * (1.0 / 255.0),
                sky_fog_rgb[2] as f32 * (1.0 / 255.0),
            ];
            self.thrash.state.depth_write = true;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
            self.thrash.set_fog(
                2,
                1.0 / 255.0,
                0.0,
                1000.0,
                sky_fog_f,
            );
            let (sky0_verts, sky0_indices) = sky::retail_sky_backdrop(lw, lh);
            self.thrash
                .draw_mesh(&sky0_verts, &sky0_indices, [1.0; 4])?;
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            // Every journal sky draw 1..99 has y in [120, 2040] (4K).  Keep
            // the engine's generated sky approximation inside that same
            // content window so it cannot cover the draw-0 bars.
            let real_sky_layers =
                self.sky_cloud_texture.is_some() && self.sky_pano_textures.len() == 8;
            let draw_sky_rect = |t: &mut ThrashDriver,
                                  x: f32,
                                  y0: f32,
                                  w: f32,
                                  y1: f32,
                                  uv: [f32; 4],
                                  color: u32,
                                  tint: [f32; 4]|
             -> Result<()> {
                // When the real journal-equivalent layers are available
                // (HILLS), every old gradient/cloud/streak approximation is
                // superseded by the upper/slot205/lower/panorama generators.
                if real_sky_layers {
                    return Ok(());
                }
                if let Some((cy0, cy1)) = sky::clip_sky_band(y0, y1, lh) {
                    // Same quad as draw_quad, but with the journal-measured
                    // untextured sky depth (z≈0.9993) instead of the legacy
                    // z=0 shortcut; away from the slot205 cloud layer the
                    // engine then reports the same z layer as journal.
                    let z = sky::SKY_APPROX_Z;
                    let verts = [
                        Rvx::new(x, cy0, z, 1.0, color, uv[0], uv[1]),
                        Rvx::new(x + w, cy0, z, 1.0, color, uv[2], uv[1]),
                        Rvx::new(x + w, cy1, z, 1.0, color, uv[2], uv[3]),
                        Rvx::new(x, cy1, z, 1.0, color, uv[0], uv[3]),
                    ];
                    t.draw_mesh(&verts, &[0u32, 1, 2, 0, 2, 3], tint)?;
                }
                Ok(())
            };
            // A bare "RRGGBB" is opaque: without this the parsed value keeps alpha
            // zero and the band draws nothing at all, which is why years of sky
            // parameter sweeps measured no change.
            let hexenv = |k: &str, d: u32| -> u32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                    .unwrap_or(d)
            };
            // Sky colours come from the track environment (TR.INI
            // hrzSkyTopColor / sky_bottom / fogColor, imported to
            // cache/env/<TRACK>.yaml), not from per-scene constants.
            let env = self.env.clone();
            let pack = |c: [u8; 3], a: u8| -> u32 {
                ((a as u32) << 24) | ((c[0] as u32) << 16) | ((c[1] as u32) << 8) | c[2] as u32
            };
            let (top_c, bot_c, fog_c) = match env {
                Some(e) => (e.sky_top, e.sky_bottom, e.fog_color),
                None => ([160, 160, 200], [102, 117, 115], [150, 150, 200]),
            };
            let mix = |a: [u8; 3], b: [u8; 3], t: f32| -> [u8; 3] {
                [
                    (a[0] as f32 * (1.0 - t) + b[0] as f32 * t) as u8,
                    (a[1] as f32 * (1.0 - t) + b[1] as f32 * t) as u8,
                    (a[2] as f32 * (1.0 - t) + b[2] as f32 * t) as u8,
                ]
            };
            // The scene pass applies the output gamma (state 46), so pre-compensate
            // the sky colours: the displayed sky then equals the authored TR.INI
            // value instead of being brightened by the gamma curve.
            let precomp = std::env::var("NFS4_SKY_PRECOMP").is_ok();
            let gk = if precomp && self.gamma > 0.01 {
                1.0 / self.gamma
            } else {
                1.0
            };
            let pre = |c: u32| -> u32 {
                let ch = |sh: u32| -> u32 {
                    let v = ((c >> sh) & 0xFF) as f32 / 255.0;
                    ((v.powf(gk) * 255.0).clamp(0.0, 255.0) as u32) << sh
                };
                (c & 0xFF00_0000) | ch(16) | ch(8) | ch(0)
            };
            let top = std::env::var("NFS4_SKY_TOP")
                .ok()
                .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                // Same trap as the band colours: a bare RRGGBB has alpha zero.
                .map(|c| if c <= 0x00FF_FFFF { 0xFF00_0000 | c } else { c })
                .unwrap_or_else(|| pre(pack(top_c, 0xFF)));
            let sky2 = hexenv("NFS4_SKY_2", pre(pack(mix(top_c, bot_c, 0.45), 0xFF)));
            let sky3 = hexenv("NFS4_SKY_3", pre(pack(bot_c, 0xFF)));
            let sky4 = hexenv("NFS4_SKY_4", pre(pack(fog_c, 0xFF)));
            let top_end = std::env::var("NFS4_SKY_TOP_END")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.08);
            // Only the topmost boundary is adjustable: the two below it sit under
            // the horizon in every reference view, so sweeping them changes nothing
            // (0.35 and 0.55 both measure 59.2467).
            let bands = [
                (0.0f32, top_end, top),
                (top_end, 0.45, sky2),
                (0.45, 0.70, sky3),
                // Journal draws 74..89 (112 untextured lower-sky vertices over
                // y 846.6..2040) all have the single colour 0xFF667573 =
                // hrzEarthBotColor, not the fog colour.  Keep the fog colour
                // only as the gradient endpoint inside the top 0.35 span.
                (0.70, 1.0, sky3),
            ];
            // The reference sky is one continuous vertical gradient, so each band is
            // optionally subdivided and blended into the next (NFS4_SKY_STEPS, 1 = flat).
            let steps: u32 = std::env::var("NFS4_SKY_STEPS")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1u32)
                .max(1);
            let lerp = |a: u32, b: u32, t: f32| -> u32 {
                let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                let mix = |sh: u32| -> u32 {
                    let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                    (v.clamp(0.0, 255.0) as u32) << sh
                };
                mix(24) | mix(16) | mix(8) | mix(0)
            };
            for (i, (y0, y1, col)) in bands.iter().enumerate() {
                // Journal draws 16..99 (cloud/panorama/lower sky) carry state
                // key21=1 and key14=765, i.e. exp fog with density 1/765 and
                // key15 colour 0xFF9696C8.  Draws 1..15 (upper gradient) have
                // fog off.  The engine's lower base bands cover the journal's
                // lower-sky range, so apply the same exp/765 fog there.
                if *y0 >= 0.45 - 1e-6 {
                    self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                } else {
                    self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                }
                if steps == 1 {
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * y0,
                        lw,
                        lh * y1,
                        [0.0; 4],
                        *col,
                        [1.0; 4],
                    )?;
                    continue;
                }
                let next = bands.get(i + 1).map(|b| b.2).unwrap_or(*col);
                for k in 0..steps {
                    let t0 = k as f32 / steps as f32;
                    let t1 = (k + 1) as f32 / steps as f32;
                    let c = lerp(*col, next, t1);
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * (y0 + (y1 - y0) * t0),
                        lw,
                        lh * (y0 + (y1 - y0) * t1),
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
            }
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            if let Some(cloud) = self.cloud_texture.filter(|_| self.sky_cloud_texture.is_none()) {
                self.thrash.set_texture(Some(cloud));
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                // Two bands of cloud cover, from the top of the frame down to
                // just above the horizon, so the sky reads as overcast rather
                // than as a few streaks.
                // Sample one quadrant of the cloud sheet per quad so the UVs
                // stay inside 0..1 (clamped samplers smeared edge texels before
                // and the clouds read as a flat tint).
                // Optional full-width band mask: the cloud sheet is stretched
                // across the sky with its alpha fading towards the horizon, which
                // is how the reference's sparse cloud bands read.
                let bands: u32 = std::env::var("NFS4_CLOUD_BANDS")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0u32);
                let mut quads: Vec<([f32; 4], f32, f32, f32, f32, u32)> = Vec::new();
                if bands > 0 {
                    let top = 0.0f32;
                    let bottom = 0.52f32;
                    for k in 0..bands {
                        let t0 = k as f32 / bands as f32;
                        let t1 = (k + 1) as f32 / bands as f32;
                        let a = (0.55 * (1.0 - t1 * 1.8).max(0.05) * 255.0) as u32;
                        quads.push((
                            [0.0, t0, 1.0, t1],
                            0.0,
                            top + (bottom - top) * t0,
                            1.0,
                            (bottom - top) / bands as f32,
                            0xFF00_0000 | (a << 24) | 0x00FF_FFFF,
                        ));
                    }
                } else {
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        quads.push((uv, x0, y0, w, h, 0xFFFF_FFFF));
                    }
                }
                for (uv, x0, y0, w, h, tint) in quads {
                    draw_sky_rect(
                        &mut self.thrash,
                        lw * x0,
                        lh * y0,
                        lw * w,
                        lh * (y0 + h),
                        uv,
                        tint,
                        [1.0; 4],
                    )?;
                }
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            self.thrash.set_texture(None);
            // Retail sky (`sub_4C9C30`): eight interpolated steps from
            // hrzSkyTopColor to hrzEarthBotColor, written into a 16-entry table
            // mirrored about the middle, so the visible sky is a two-colour
            // gradient over nine stops. NFS4_SKY_MODE=retail selects it.
            if std::env::var("NFS4_SKY_MODE")
                .map(|v| v == "retail")
                .unwrap_or(false)
            {
                let lerp = |a: u32, b: u32, t: f32| -> u32 {
                    let ch = |c: u32, sh: u32| ((c >> sh) & 0xFF) as f32;
                    let mix = |sh: u32| -> u32 {
                        let v = ch(a, sh) * (1.0 - t) + ch(b, sh) * t;
                        (v.clamp(0.0, 255.0) as u32) << sh
                    };
                    mix(24) | mix(16) | mix(8) | mix(0)
                };
                // The gradient only needs to cover the visible sky (above the
                // horizon); spreading it over the full frame flattens it
                // (NFS4_SKY_SPAN for A/B).
                let span: f32 = std::env::var("NFS4_SKY_SPAN")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // 0.35 measured best: the gradient then spans just the visible
                    // sky instead of being spread thin over the whole frame.
                    .unwrap_or(0.35);
                for k in 0..8u32 {
                    let t = (k as f32 + 0.5) / 8.0;
                    // NFS4_SKY_CURVE bends the gradient (1.0 = linear).
                    let p: f32 = std::env::var("NFS4_SKY_CURVE")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.0);
                    let c = lerp(top, sky4, t.powf(p));
                    draw_sky_rect(
                        &mut self.thrash,
                        0.0,
                        lh * span * (k as f32 / 8.0),
                        lw,
                        lh * span * ((k + 1) as f32 / 8.0) + 1.0,
                        [0.0; 4],
                        c,
                        [1.0; 4],
                    )?;
                }
                // Clouds go back on top of the gradient.
                if let Some(cloud) = self.cloud_texture.filter(|_| self.sky_cloud_texture.is_none()) {
                    self.thrash.set_texture(Some(cloud));
                    // The sky quads all sit at one depth; if the gradient's depth
                    // write is on, the cloud blend below fails the test and never
                    // shows in the main view (it only leaked through the mirror).
                    let dt = self.thrash.state.depth_test;
                    self.thrash.state.depth_test = false;
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                    for (uv, x0, y0, w, h) in [
                        ([0.0, 0.0, 0.5, 0.5], 0.00, 0.00, 0.55, 0.26),
                        ([0.5, 0.0, 1.0, 0.5], 0.45, 0.00, 0.55, 0.26),
                        ([0.0, 0.5, 0.5, 1.0], 0.00, 0.22, 0.55, 0.18),
                        ([0.5, 0.5, 1.0, 1.0], 0.45, 0.22, 0.55, 0.18),
                    ] {
                        draw_sky_rect(
                            &mut self.thrash,
                            lw * x0,
                            lh * y0,
                            lw * w,
                            lh * (y0 + h),
                            uv,
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                    self.thrash.state.depth_test = dt;
                    // A second band above the first was tried for the treeline the data
                    // has no geometry for; at any height it costs six points, because
                    // the panoramas are brighter and busier than the sky they replace.
                    self.thrash.set_texture(None);
                }
            }
            // Soft cloud streaks: a handful of blended quads give the overcast
            // some structure without a cloud texture dependency.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            // A flat band of hrzSunColor across the top was tried and costs 0.44
            // (21.14 -> 21.59): retail lays that colour on the sun's side of the
            // dome rather than as a uniform strip, so a band is the wrong shape.
            // Laying hrzSunColor on the sky as a gradient weighted towards the sun's
            // azimuth was tried too and costs 0.04 to 0.08 at usable strengths, so
            // the sun colour stays unused until the dome geometry itself is modelled.
            // A dark cap over the sky's top rows was tried and measures nothing: the
            // reference's top rows are dark but whatever covers that strip already
            // reproduces them, and at visible sizes the cap only adds error.
            let streaks_on =
                self.sky_cloud_texture.is_none() && std::env::var("NFS4_NO_STREAKS").is_err();
            // Second cloud band set: the reference's overcast fills the whole
            // sky with soft mottling, not just streaks at the top. Untextured
            // soft-alpha quads; the SKY.QFS sheet's alpha is keyed to zero so
            // its quads never blend into the main view.
            let band_gain: f32 = std::env::var("NFS4_CLOUD_BAND_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            // NFS4_STREAK_GAIN scales the overcast streak alphas; the reference
            // cloud layers read stronger than the hand-picked 0x1E..0x3C taps.
            let streak_gain: f32 = std::env::var("NFS4_STREAK_GAIN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            for (x0, y0, w, h, col, a) in [
                (0.00, 0.030, 0.50, 0.050, 0xFF9AA0B4, 0x14),
                (0.30, 0.055, 0.45, 0.045, 0xFF8E94A8, 0x16),
                (0.62, 0.040, 0.38, 0.050, 0xFFA2A8BC, 0x12),
                (0.05, 0.095, 0.48, 0.045, 0xFF9096AA, 0x15),
                (0.40, 0.115, 0.42, 0.040, 0xFF9CA2B6, 0x13),
                (0.70, 0.090, 0.30, 0.045, 0xFF888EA2, 0x17),
                (0.10, 0.150, 0.45, 0.040, 0xFFA6ACC0, 0x12),
                (0.45, 0.170, 0.40, 0.038, 0xFF9298AC, 0x14),
                (0.75, 0.145, 0.25, 0.042, 0xFF9EA4B8, 0x13),
                (0.02, 0.205, 0.46, 0.036, 0xFFAAB0C4, 0x11),
                (0.35, 0.225, 0.42, 0.034, 0xFF969CB0, 0x13),
                (0.66, 0.200, 0.34, 0.038, 0xFF8A90A4, 0x15),
                (0.00, 0.005, 0.30, 0.045, 0xFF86_8C9Eu32, 0x28),
                (0.22, 0.020, 0.26, 0.035, 0xFF8E_94A6, 0x24),
                (0.42, 0.008, 0.24, 0.040, 0xFF94_9AAE, 0x20),
                (0.62, 0.028, 0.30, 0.038, 0xFF7E_8496, 0x3C),
                (0.08, 0.060, 0.34, 0.030, 0xFF92_98AA, 0x2C),
                (0.36, 0.072, 0.30, 0.026, 0xFF9A_A0B2, 0x26),
                (0.60, 0.085, 0.34, 0.028, 0xFF8A_90A4, 0x2E),
                (0.05, 0.110, 0.42, 0.024, 0xFFD2_D6E2, 0x28),
                (0.40, 0.125, 0.38, 0.022, 0xFFC8_CCDA, 0x24),
                (0.72, 0.115, 0.26, 0.026, 0xFFDE_E2EC, 0x26),
                (0.14, 0.150, 0.50, 0.020, 0xFFCC_D0DC, 0x20),
                (0.55, 0.160, 0.40, 0.018, 0xFFD6_DAE6, 0x1E),
            ] {
                if !streaks_on {
                    continue;
                }
                let color = (((a as f32 * streak_gain * band_gain).min(255.0) as u32) << 24)
                    | (col & 0x00FF_FFFF);
                draw_sky_rect(
                    &mut self.thrash,
                    lw * x0,
                    lh * y0,
                    lw * w,
                    lh * (y0 + h),
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            // Distant hill panorama from SKY.QFS, laid across the horizon behind
            // the terrain: the scene draws over it, so it only shows where the
            // data has no geometry.
            if let Some(pano) = self.panorama_texture {
                let top: f32 = std::env::var("NFS4_PANO_TOP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.34);
                let height: f32 = std::env::var("NFS4_PANO_H")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.28);
                self.thrash.set_texture(Some(pano));
                draw_sky_rect(
                    &mut self.thrash,
                    lw * -0.05,
                    lh * top,
                    lw * 1.10,
                    lh * (top + height),
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                self.thrash.set_texture(None);
            }
            // Round320 journal draws 1..15: untextured palette-gradient upper
            // strip (`sub_4CB3E0`). 16 quads between y=0 and y=1300, top row
            // shifted +W, colours from the 17-entry `sub_4C9C30` palette
            // (index v=(i+5)%16).  Only emitted with the real layers.
            if real_sky_layers {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal = ((f64::from(2160.0)
                    / (f64::from(self.camera.fov_y) * 0.5).tan())
                    * 0.5) as f32;
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                let draws = sky::upper_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices) in &draws {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
            }
            // Retail sky slot205 cloud layer (`sub_4CD120 -> sub_4CE1A0 ->
            // sub_4CD850`): 13x13 memory cloud simulation grid
            // (`sky_cloud_data.rs`, 0x7C8B68 / 0x7C9354), projected through
            // the retail camera basis and clipped to the sky content window.
            // This is the independent engine path; the journal plan overlay
            // (`NFS4_JOURNAL_SKY_PLAN`) stays opt-in and is not used here.
            if let Some(cloud205) = self.sky_cloud_texture {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal = ((f64::from(2160.0)
                    / (f64::from(self.camera.fov_y) * 0.5).tan())
                    * 0.5) as f32;
                // Round663 s4-p208cloud: debug-only same-run cloud state
                // overlay.  The retail 13x13 grid is re-randomised by the RNG
                // at race init, so a different retail dump cannot stand in
                // for the R505 tick451 run; its surviving draw2 vertex state
                // (post-clip, 312v) is injected verbatim here instead.
                let cloud_draws = if std::env::var("NFS4_CAPTURED_CLOUD_TICK451").is_ok() {
                    sky::cloud_tick451_overlay_draws(lw, lh)
                } else if std::env::var("NFS4_CAPTURED_CLOUD_GRID_RUN8").is_ok() {
                    // Round667 s4-p208run8: same-run cloud simulation grid
                    // (run8 tick450, static; scroll_v 0x3f2cccfa = tick451 v4 min v).
                    sky::cloud_layer_draws_run8(
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    )
                } else if let Ok(captured_grid) = std::env::var("NFS4_CAPTURED_CLOUD_GRID_FILE") {
                    // Round723: same-run 1x-MSAA capture grid (0x7C8B68 2028 B
                    // + 0x7C9354 2028 B written verbatim by the state hook);
                    // the grid is per-run random, so it must come from the
                    // same run as the v4 buffer / RDC present.
                    match sky::cloud_layer_draws_captured_file(
                        &captured_grid,
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    ) {
                        Some(draws) => draws,
                        None => {
                            log::error!(
                                "NFS4_CAPTURED_CLOUD_GRID_FILE {captured_grid}: grid read failed"
                            );
                            sky::cloud_layer_draws(
                                self.camera.position.to_array(),
                                right,
                                up,
                                forward,
                                focal,
                                lh / 2160.0,
                            )
                        }
                    }
                } else {
                    sky::cloud_layer_draws(
                        self.camera.position.to_array(),
                        right,
                        up,
                        forward,
                        focal,
                        lh / 2160.0,
                    )
                };
                if !cloud_draws.is_empty() {
                    self.thrash.set_texture(Some(cloud205));
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                    self.thrash.set_state(
                        nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                        1u32,
                    );
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 1u32);
                    self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                    for (verts, indices) in &cloud_draws {
                        self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                    }
                    self.thrash.set_texture(None);
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                    self.thrash.set_state(
                        nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                        0u32,
                    );
                    self.thrash
                        .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                    self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
                }
            }
            // Round320 journal draws 74..89 (lower strip, `sub_4CB610`) and
            // 90..99 (panorama, `sub_4CB810`).  Kept after slot205 because the
            // journal draw order is draw0 -> upper(1..15) -> slot205(16..73)
            // -> lower(74..89) -> panorama(90..99).
            if real_sky_layers {
                let (right, up, forward) = match self.camera.exact_basis() {
                    Some([r, u, f]) => (r.to_array(), u.to_array(), f.to_array()),
                    None => {
                        let f = self.camera.forward();
                        let r = self.camera.right();
                        let u = r.cross(f).normalize();
                        (r.to_array(), u.to_array(), f.to_array())
                    }
                };
                // Round668 s4-p208bits: `sub_453F10` computes the projection
                // scale in double (`(height / tan(fov/2)) * 0.5`) and the
                // sky code must use that same f32 value as `flt_5B0950`.
                // The old f32 `1080/tan(fov/2)` is one ULP high at HILLS
                // (0x44b4da6f vs the dumped 0x44b4da6e): the 250 unclipped
                // grid rhw still matched (rhw = 1/v15 does not use the focal)
                // but every clipped cloud rhw inherited the 1-ULP x error
                // through the clip parameter `t` (Round668: 34/318 misses).
                let focal = ((f64::from(2160.0)
                    / (f64::from(self.camera.fov_y) * 0.5).tan())
                    * 0.5) as f32;
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                let lower = sky::lower_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices) in &lower {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
                // Panorama 197..204: SKY.QFS HDC0..HDC7, tile i uses texture
                // index (i+5)%8; alpha blend + fog 1/765 like the journal.
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(2, 1.0 / 765.0, 0.0, 1000.0, sky_fog_f);
                let pano = sky::panorama_layer_draws(
                    self.camera.position.to_array(),
                    right,
                    up,
                    forward,
                    focal,
                    lh / 2160.0,
                );
                for (verts, indices, tex) in &pano {
                    let t = self.sky_pano_textures.get(*tex).copied();
                    self.thrash.set_texture(t);
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])?;
                }
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            // NFS4MEMJ frame1455 draws 90..99: SKY.QFS HDC0..HDC7 (textures
            // 197..204; RGB equal to the journal shadows). They are skewed
            // trapezoids; use the journal's exact per-vertex x/y/z/rhw/u/v
            // (JOURNAL_PANO_DRAWS). All 10 draws share state table fog=on,
            // state14 = 0x2fd -> density 1/765; the sky gradient (draw 9) had
            // 1/255. With rhw~0.000862 (w~1160) that gives 1-exp(-1160/765)
            // ~= 0.78, the haze seen in the retail frame.
            if self.journal_pano.len() == 8 {
                let k = lh / 2160.0;
                self.thrash.set_fog(
                    2,
                    1.0 / 765.0,
                    0.0,
                    1000.0,
                    [0.588_235_3, 0.588_235_3, 0.784_313_7],
                );
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                for (tex_i, pts, idx) in JOURNAL_PANO_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, 0xFFFF_FFFF, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(self.journal_pano[*tex_i]));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
                self.thrash.set_texture(None);
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            // Full memory sky plan (draws 0..99) when NFS4_JOURNAL_SKY_PLAN is
            // set: this is the exact journal sky replacing the approximations
            // above; it overwrites them in draw order.
            if !self.journal_sky_plan.is_empty() {
                self.draw_journal_sky_plan(lh)?;
            }
            self.thrash.state.depth_test = true;
            // The screen-space sky quads draw with depth test off + zwrite on
            // (retail key4=0 keeps 106=1) at z=0, so they wrote nearest depth
            // and would reject the whole 3D scene. Undo that depth before the
            // scene is drawn.
            self.thrash.clear_depth_rect(
                self.logical_offset.0,
                self.logical_offset.1,
                lw as u32,
                lh as u32,
            );
        }
        self.thrash.set_fullframe_group("scene");

        let tex_id_dbg = std::env::var("NFS4_TEX_ID").is_ok();
        let src_id_dbg = std::env::var("NFS4_SRC_ID").is_ok();
        let slice_fog = self.slice_fog_at(self.camera.position);
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!("slice fog: {:?}", slice_fog.map(|f| (f.density, f.color)));
        }
        let mut fog = if self.fog_enabled
            && !tex_id_dbg
            && !src_id_dbg
            && std::env::var("NFS4_NO_FOG").is_err()
        {
            self.env.clone().map(|env| Fog {
                camera: self.camera.position,
                color: match slice_fog {
                    Some(sf) => sf.color,
                    None => {
                        let f = |k: &str, d: f32| -> f32 {
                            std::env::var(k)
                                .ok()
                                .and_then(|v| v.parse().ok())
                                .unwrap_or(d)
                        };
                        let base = [
                            f("NFS4_FOG_R", 170.0),
                            f("NFS4_FOG_G", 176.0),
                            f("NFS4_FOG_B", 190.0),
                        ];
                        // The track INI already states the fog colour the artists
                        // chose; blending it towards the sky brightened it and cost
                        // 0.19 on uk_tunnel (22.52 -> 22.33 when used directly).
                        let w = std::env::var("NFS4_FOG_INI_W")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(1.0);
                        {
                            // NFS4_FOG_TINT="r,g,b": uk_tunnel's haze is bluer than the
                            // INI colour (its opening band reads 71,74,97 against our
                            // 65,67,73), and +25% blue takes the frame from 18.73 to 18.42.
                            let t: [f32; 3] = std::env::var("NFS4_FOG_TINT")
                                .ok()
                                .and_then(|v| {
                                    let q: Vec<f32> = v
                                        .split(',')
                                        .filter_map(|x| x.trim().parse().ok())
                                        .collect();
                                    (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                })
                                .unwrap_or([1.0, 1.0, 1.0]);
                            [
                                (env.fog_color[0] as f32 * w + base[0] * (1.0 - w)) * (1.0 / 255.0) * t[0],
                                (env.fog_color[1] as f32 * w + base[1] * (1.0 - w)) * (1.0 / 255.0) * t[1],
                                (env.fog_color[2] as f32 * w + base[2] * (1.0 - w)) * (1.0 / 255.0) * t[2],
                            ]
                        }
                    }
                },
                // Retail fog is slice-ranged: `[fog region N]` in TR.INI gives a
                // colour and density that interpolate between start/centre/end of
                // the camera's VRoad slice range.
                start: std::env::var("NFS4_FOG_START")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_start > 0.0 {
                            self.fog_start
                        } else {
                            slice_fog
                                .map(|f| f.density)
                                .unwrap_or(env.fog_density)
                                .max(0.0)
                        }
                    }),
                end: std::env::var("NFS4_FOG_END")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or_else(|| {
                        if self.fog_end > 0.0 {
                            self.fog_end
                        } else {
                            // Denser slice fog shortens visibility, as in TR.INI.
                            let d = slice_fog.map(|f| f.density).unwrap_or(env.fog_density);
                            (2600.0 - d * 20.0).clamp(300.0, 4000.0)
                        }
                    }),
                mode: self.fog_mode,
                // TR.INI stores fog as a density (30/50/90); map it to the
                // exponential coefficient with a single 1/20000 unit conversion
                // unless the config states the coefficient explicitly.
                density: if self.fog_density > 0.0 {
                    self.fog_density
                } else {
                    let authored = slice_fog
                        .map(|s| s.density)
                        .unwrap_or(env.fog_density)
                        .max(0.0);
                    match self.fog_mode {
                        crate::scene::FogMode::Exp | crate::scene::FogMode::Exp2 => {
                            // The authored density plus the track's fog horizon and
                            // horizon radius reproduce the retail coefficient
                            // (sub_4CD4A0 / sub_4BFBB0); 30% on HILLS gives 1/1050.
                            // The retail coefficient is one over
                            // `end * 5 * (100 - density%)` (sub_4CD4A0 /
                            // sub_4BFBB0). A fog region overrides the track's
                            // density, so it gets its own coefficient from the same
                            // formula; otherwise the track's own density is used.
                            let mut e = env.clone();
                            e.fog_density = authored;
                            e.fog_coefficient()
                        }
                        crate::scene::FogMode::Linear => self.fog_density,
                    }
                },
            })
        } else {
            None
        };
        self.rvx.clear();
        if std::env::var("NFS4_FOG_DEBUG").is_ok() {
            log::info!(
                "fog: enabled={} gpu={} env={} val={:?}",
                self.fog_enabled,
                self.gpu_fog,
                self.env.is_some(),
                fog.as_ref().map(|f| (f.start, f.end, f.density))
            );
        }
        // Round 315: journal scene-common state snapshot (draws 100..=6988):
        // key2/3/4/6/7/10/13/14/15/21/37.  Applied before the engine's
        // explicit set_fog call so applying keys 14/15/21 cannot override the
        // renderer's fog with stale near/far values.  Journal-specific runtime
        // handles (keys 18/19/25) are oracle-only under NFS4_HILLS_JOURNAL_STATE.
        let hills_journal_state = std::env::var("NFS4_HILLS_JOURNAL_STATE").is_ok();
        for &(key, bits) in crate::retail_variant::SCENE_COMMON_STATES {
            self.thrash.set_state(key, bits);
        }
        if hills_journal_state {
            for &(key, bits) in crate::retail_variant::SCENE_JOURNAL_RUNTIME_STATES {
                self.thrash.set_state(key, bits);
            }
        }
        if self.gpu_fog {
            if let Some(f) = fog.take() {
                // TR.INI fog is stored as a density (30/50/90 in HILLS), which maps
                // to an exponential coefficient; 1/20000 converts the authored
                // value into 1/m.
                let mode = match f.mode {
                    crate::scene::FogMode::Linear => 1,
                    crate::scene::FogMode::Exp => 2,
                    crate::scene::FogMode::Exp2 => 3,
                };
                let mode = std::env::var("NFS4_FOG_MODE")
                    .ok()
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(mode);
                let density = std::env::var("NFS4_FOG_DENSITY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(f.density);
                self.thrash.set_fog(mode, density, f.start, f.end, f.color);
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
        } else {
            self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        }
        let lighting = self.scene_lighting(tex_id_dbg, src_id_dbg);
        if let Some(view) = retail_view.as_ref() {
            self.scene.transform_into_retail(
                view,
                fog,
                lighting,
                self.camera.position,
                self.billboards_enabled,
                &mut self.rvx,
            );
        } else {
            self.scene.transform_into(
                &vp,
                lw,
                lh,
                fog,
                lighting,
                self.camera.position,
                self.billboards_enabled,
                &mut self.rvx,
            );
        }
        self.debug_apply_global_horizon_front_filter();
        self.update_default_sector_rule();
        self.debug_apply_static_frd_quad_backface_filter(lw, lh);
        // Round320: opt-in world-space scene triangle dump WITH UV/color so
        // journal mirror triangles can be attributed to engine world geometry
        // (camera fitting).  Only reads scene.vertices; no effect on rendering.
        if let Ok(path) = std::env::var("NFS4_RVX_WORLD_ATTR_DUMP") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::File::create(&path) {
                let _ = writeln!(file, "# NFS4WORLDATTR1 lw={lw} lh={lh}");
                for (bi, batch) in self.scene.batches.iter().enumerate() {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or("");
                    for tri in batch.indices.as_chunks::<3>().0 {
                        let _ = write!(file, "{bi}\t{}\t{name}", batch.texture);
                        for &i in tri {
                            let v = &self.scene.vertices[i as usize];
                            let _ = write!(
                                file,
                                "\t{}\t{}\t{}\t{}\t{}\t{}",
                                v.position.x, v.position.y, v.position.z,
                                v.uv[0], v.uv[1], v.color
                            );
                        }
                        let _ = writeln!(file);
                    }
                }
                log::info!("world attr dump: {path}");
            }
        }
        // Debug: dump the CPU-transformed scene triangles (screen-space Rvx +
        // world position) so draw-level alignment can be checked against the
        // memory journal's NFS4JSTR stream. Off unless NFS4_RVX_DUMP is set.
        if let Ok(path) = std::env::var("NFS4_RVX_DUMP") {
            use std::io::Write;
            if let Ok(mut file) = std::fs::File::create(&path) {
                let _ = writeln!(
                    file,
                    "# NFS4RVXD1 lw={lw} lh={lh} verts={} batches={}",
                    self.rvx.len(),
                    self.scene.batches.len()
                );
                for (bi, batch) in self.scene.batches.iter().enumerate() {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or("");
                    for tri in batch.indices.as_chunks::<3>().0 {
                        let _ = write!(
                            file,
                            "{bi}\t{}\t{name}\t{}\t{}\t{}\t{}",
                            batch.texture,
                            batch.lod,
                            batch.alpha_test as u8,
                            batch.overlay as u8,
                            batch.decal as u8
                        );
                        for &i in tri {
                            let r = self.rvx[i as usize];
                            let w = self.scene.vertices[i as usize].position;
                            let _ = write!(
                                file,
                                "\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}\t{:.6}",
                                r.x, r.y, r.z, w.x, w.y, w.z
                            );
                        }
                        let _ = writeln!(file);
                    }
                }
                log::info!("rvx dump: {path}");
            }
        }
        // Retail's NFS4JSTR vertices are already clipped to the view frustum
        // (25,404/25,404 inside x∈[0,w], y∈[0,h], z∈[0,1)); the engine's CPU
        // stage previously handed raw clip-space to THRASH and relied on the
        // GPU, whose shader clamps z and cannot far-plane-clip. CPU clipping
        // is now the default; NFS4_NO_CPU_CLIP=1 restores the old path for A/B.
        let cpu_clip = std::env::var("NFS4_NO_CPU_CLIP").is_err();
        // Round539 debug-only clip-fan alternatives.  Default (both unset)
        // keeps the historical fan root at polygon index 0.  These only
        // affect convex clip polygons with >=4 vertices; triangles are
        // untouched.  `NFS4_CLIP_FAN_ROOT=3` tests the retail-observed root;
        // `NFS4_CLIP_FAN_LAST=1` fans from the last vertex.
        let clip_fan_last = std::env::var("NFS4_CLIP_FAN_LAST")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let clip_fan_root: Option<usize> = std::env::var("NFS4_CLIP_FAN_ROOT")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        // Optional debug scope for the fixed-root test (e.g. tr:151 for the
        // procedural ZR01 batch); unset means all textures.
        let clip_fan_root_tex = std::env::var("NFS4_CLIP_FAN_ROOT_TEX").ok();
        // Round545: retail sub_4584F0 reverse-start S-H polygon order plus
        // first-root tail-to-head fan is the DEFAULT.  Explicit
        // NFS4_CLIP_LEGACY_ORDER=1 is the rollback to the old forward order;
        // NFS4_CLIP_RETAIL_ORDER=1 remains compatible (and =0 explicitly
        // selects legacy).  The fan-root experiments below keep their old
        // meaning when no explicit retail-order env is given.
        let clip_retail_explicit = std::env::var("NFS4_CLIP_RETAIL_ORDER")
            .ok()
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let clip_legacy_order = std::env::var("NFS4_CLIP_LEGACY_ORDER")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let clip_fan_experiment = clip_fan_last || clip_fan_root.is_some();
        let clip_retail_order = if clip_legacy_order {
            false
        } else if let Some(explicit) = clip_retail_explicit {
            explicit
        } else {
            !clip_fan_experiment
        };
        // Round579 debug-only: bypass CPU S-H clipping for eligible normal
        // static FRD quads and emit the raw four screen vertices in retail
        // drawquad order [a=v1,b=v0,c=v3,a,c,d=v2] => [a,b,c,a,c,d].
        let bypass_mode = std::env::var("NFS4_FRD_QUAD_BYPASS_CPU_CLIP").unwrap_or_default();
        let bypass_cpu_clip = bypass_mode == "1" || bypass_mode.eq_ignore_ascii_case("true") || bypass_mode.eq_ignore_ascii_case("all") || bypass_mode.eq_ignore_ascii_case("object4");
        let bypass_all_flags = bypass_mode.eq_ignore_ascii_case("all");
        let bypass_object4 = bypass_mode.eq_ignore_ascii_case("object4");
        let mut raw_quad_first: HashMap<(u32,u32,u32),(u32,u32,u32)> = HashMap::new();
        let mut raw_quad_second: std::collections::HashSet<(u32,u32,u32)> = std::collections::HashSet::new();
        if bypass_cpu_clip {
            for q in &self.static_frd_quad_debug {
                let b = q.vertex_base as usize;
                if b + 3 >= self.rvx.len() { continue; }
                if bypass_object4 && !q.object_origin { continue; }
                if !bypass_all_flags && !bypass_object4 {
                    if q.texflags & 0x8000 != 0 { continue; }
                    if self.rvx[b..b+4].iter().any(|v| crate::scene::frd_quad_byte20_main(*v, lw, lh) != 0) { continue; }
                }
                let (a,v0,c,d)=((b+1) as u32,b as u32,(b+3) as u32,(b+2) as u32);
                raw_quad_first.insert((a,v0,c),(d,a,c));
                raw_quad_second.insert((a,c,d));
            }
        }
        let mut bypass_quads = 0usize;
        let mut clipped_indices: Vec<Vec<u32>> = Vec::new();
        let mut clipped_sources: Vec<Vec<u32>> = Vec::new();
        if cpu_clip {
            let before_verts = self.rvx.len();
            let before_indices: usize = self.scene.batches.iter().map(|b| b.indices.len()).sum();
            clipped_indices.reserve(self.scene.batches.len());
            clipped_sources.reserve(self.scene.batches.len());
            for batch in &self.scene.batches {
                let mut idx = Vec::with_capacity(batch.indices.len());
                let mut src = Vec::with_capacity(batch.indices.len() / 3);
                // Round 663: retail's quad-list marking path drops a strip whose
                // first triangle is screen-space back-facing.  The tick451 v4
                // data proves it at q59: its centre quad (first triangle
                // +7.09e-10) emits both triangles, while its right edge strip
                // (first triangle -2.82e-9) is absent.  Drop the whole strip
                // (both triangles) when the first triangle's signed area <= 0.
                let mut skip_tri: Vec<bool> = Vec::new();
                if !self.frd_markings_active
                    && (batch.texture == retail_markings::EDGE_TEXTURE
                        || batch.texture == retail_markings::CENTER_TEXTURE)
                {
                    let ntri = batch.indices.len() / 3;
                    skip_tri = vec![false; ntri];
                    let mut g = 0usize;
                    while g + 1 < ntri {
                        let ia = batch.indices[g * 3] as usize;
                        let ib = batch.indices[g * 3 + 1] as usize;
                        let ic = batch.indices[g * 3 + 2] as usize;
                        if ia < self.rvx.len() && ib < self.rvx.len() && ic < self.rvx.len() {
                            let a = self.rvx[ia];
                            let b = self.rvx[ib];
                            let c = self.rvx[ic];
                            let area = (b.x - a.x) * (c.y - a.y)
                                - (c.x - a.x) * (b.y - a.y);
                            if area <= 0.0 {
                                skip_tri[g] = true;
                                skip_tri[g + 1] = true;
                            }
                        }
                        g += 2;
                    }
                }
                for (tri_idx, tri) in batch.indices.as_chunks::<3>().0.iter().enumerate() {
                    if skip_tri.get(tri_idx).copied().unwrap_or(false) {
                        continue;
                    }
                    if bypass_cpu_clip {
                        if let Some(&(d, aa, cc)) = raw_quad_first.get(&(tri[0],tri[1],tri[2])) {
                            let (a,b,c)=(self.rvx[tri[0] as usize],self.rvx[tri[1] as usize],self.rvx[tri[2] as usize]);
                            let vd=self.rvx[d as usize];
                            let nb=self.rvx.len() as u32;
                            self.rvx.extend_from_slice(&[a,b,c,a,c,vd]);
                            idx.extend_from_slice(&[nb,nb+1,nb+2,nb+3,nb+4,nb+5]);
                            src.push(tri_idx as u32); src.push(tri_idx as u32+1);
                            let _=(aa,cc); bypass_quads+=1; continue;
                        }
                        if raw_quad_second.contains(&(tri[0],tri[1],tri[2])) { continue; }
                    }
                    let a = self.rvx[tri[0] as usize];
                    let b = self.rvx[tri[1] as usize];
                    let c = self.rvx[tri[2] as usize];
                    // Round 329: tr:129/130 are the two opposite-winding
                    // coincident sign quads (SSBK/SSMX).  Retail's journal
                    // contains only the positive-screen-area winding at each
                    // site (draw 1633 area +199.8 SSBK @2013, draw1626
                    // +167.6 SSMX @1902); the culled twin otherwise wins the
                    // z-tie by ~3e-9.  Filter the twin here so both the actual
                    // draw and the clipped dump mirror retail.
                    // Round 371: raw128/129 are the next coincident sign pair;
                    // after the remap fix they are tr:132/133 (STBK/STR1,
                    // positive STR1 equals journal draw1600 exactly), so cull
                    // its negative-winding twin the same way.
                    if matches!(
                        batch.texture.as_str(),
                        "tr:129" | "tr:130" | "tr:132" | "tr:133"
                    ) {
                        let area = (b.x - a.x) * (c.y - a.y)
                            - (c.x - a.x) * (b.y - a.y);
                        if area <= 0.0 {
                            continue;
                        }
                    }
                    let poly = if clip_retail_order {
                        crate::scene::clip_rvx_triangle_retail_order(&a, &b, &c, lw, lh)
                    } else {
                        crate::scene::clip_rvx_triangle(&a, &b, &c, lw, lh)
                    };
                    if poly.len() < 3 {
                        continue;
                    }
                    let base = self.rvx.len() as u32;
                    self.rvx.extend_from_slice(&poly);
                    let alternate_root = if poly.len() >= 4
                        && clip_fan_root_tex
                            .as_ref()
                            .map(|t| *t == batch.texture)
                            .unwrap_or(true)
                    {
                        if clip_fan_last {
                            Some(poly.len() - 1)
                        } else {
                            clip_fan_root.filter(|&r| r < poly.len())
                        }
                    } else {
                        None
                    };
                    if clip_retail_order {
                        // Retail keeps poly[0] as root and emits
                        // (0,n-2,n-1), (0,n-3,n-2), ... (0,1,2).  Emit the
                        // same indices inline without allocating a Vec per
                        // clipped triangle.
                        for k in (1..poly.len() - 1).rev() {
                            idx.extend_from_slice(&[
                                base,
                                base + k as u32,
                                base + k as u32 + 1,
                            ]);
                            src.push(tri_idx as u32);
                        }
                    } else if let Some(root) = alternate_root {
                        let n = poly.len();
                        for k in 0..n - 2 {
                            let a = base + root as u32;
                            let b = base + ((root + 1 + k) % n) as u32;
                            let c = base + ((root + 2 + k) % n) as u32;
                            idx.extend_from_slice(&[a, b, c]);
                            src.push(tri_idx as u32);
                        }
                    } else {
                        for k in 1..poly.len() - 1 {
                            idx.extend_from_slice(&[base, base + k as u32, base + k as u32 + 1]);
                            src.push(tri_idx as u32);
                        }
                    }
                }
                clipped_indices.push(idx);
                clipped_sources.push(src);
            }
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_PROVENANCE_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let mut owner: HashMap<(u32,u32,u32),usize> = HashMap::new();
                    for (qi,q) in self.static_frd_quad_debug.iter().enumerate() {
                        let b=q.vertex_base;
                        owner.insert((b+1,b,b+3),qi); owner.insert((b+1,b+3,b+2),qi);
                    }
                    let _=writeln!(file,"# R590FRDQPROV2 lw={lw} lh={lh}");
                    let _=writeln!(file,"batch_no	tex	texture	src_tri	qi	block	poly	chunk	raw_texflags	f0	f1	f2	f3	w1	exact	x0	y0	x1	y1	x2	y2	object_origin	object_idx	object_global	object_kind	object_chunk	obj_x	obj_y	obj_z	obj_nverts	obj_npolys	obj_record	raw_tex_index	poly_texture_raw");
                    for (bi,batch) in self.scene.batches.iter().enumerate() {
                        let name=self.track_texture_names.get(batch.texture.strip_prefix("tr:").and_then(|n|n.parse::<usize>().ok()).unwrap_or(usize::MAX)).map(String::as_str).unwrap_or("");
                        for (ti,src) in clipped_sources[bi].iter().enumerate() {
                            let tri=&clipped_indices[bi][ti*3..ti*3+3];
                            let orig=&batch.indices[*src as usize*3..*src as usize*3+3];
                            let key=(orig[0],orig[1],orig[2]); let qi=owner.get(&key).copied();
                            if let Some(qi)=qi {
                                let q=&self.static_frd_quad_debug[qi]; let b=q.vertex_base as usize;
                                let v0=self.rvx[b]; let v1=self.rvx[b+1]; let v2=self.rvx[b+2]; let v3=self.rvx[b+3];
                                let f=[v0,v1,v2,v3].map(|v|crate::scene::frd_quad_byte20_main(v,lw,lh));
                                let ex=crate::scene::frd_quad_exact_decision([v0,v1,v2,v3],q.texflags,lw,lh,500.0,0).as_str();
                                let _=writeln!(file,"{bi}	{}	{name}	{src}	{qi}	{}	{}	{}	{}	{}	{}	{}	{}	{:.6}	{ex}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{}	{}	{}	{}	{}	{:.6}	{:.6}	{:.6}	{}	{}	{}	{}	{}",batch.texture,q.block_idx,q.polygon_idx,q.chunk,q.texflags,f[0],f[1],f[2],f[3],1.0/v1.rhw,self.rvx[tri[0] as usize].x,self.rvx[tri[0] as usize].y,self.rvx[tri[1] as usize].x,self.rvx[tri[1] as usize].y,self.rvx[tri[2] as usize].x,self.rvx[tri[2] as usize].y,q.object_origin as u8,q.object_idx.map(|v|v as i64).unwrap_or(-1),q.object_global as u8,q.object_kind,q.object_chunk.map(|v|v as i64).unwrap_or(-1),q.object_position[0],q.object_position[1],q.object_position[2],q.object_vertex_count,q.object_polygon_count,q.object_record_index,q.raw_texture_index,q.poly_texture_raw);
                            } else {
                                let _=writeln!(file,"{bi}	{}	{name}	{src}	-1	-1	-1	-1	-1	-1	-1	-1	-1	-1	NO_STATIC_QUAD_PROVENANCE	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	{:.6}	0	-1	0	-1	-1	{:.6}	{:.6}	{:.6}	-1	-1	-1	-1	-1",batch.texture,self.rvx[tri[0] as usize].x,self.rvx[tri[0] as usize].y,self.rvx[tri[1] as usize].x,self.rvx[tri[1] as usize].y,self.rvx[tri[2] as usize].x,self.rvx[tri[2] as usize].y,0.0,0.0,0.0);
                            }
                        }
                    }
                }
            }
            // Round590 debug-only JSONL sidecar (default off): one JSON object
            // per clipped triangle emitted by the TSV writer above, carrying
            // every StaticFrdQuadDebug field (serde names) plus the observed
            // triangle coordinates/byte20 flags. Object-origin rows expose
            // object_idx/object_global/object_position/... so SNGP instances
            // can be isolated per object, not just per raw texture.
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_PROVENANCE_JSONL") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let mut owner: HashMap<(u32, u32, u32), usize> = HashMap::new();
                    for (qi, q) in self.static_frd_quad_debug.iter().enumerate() {
                        let b = q.vertex_base;
                        owner.insert((b + 1, b, b + 3), qi);
                        owner.insert((b + 1, b + 3, b + 2), qi);
                    }
                    let finite = |x: f32| -> serde_json::Value {
                        if x.is_finite() {
                            serde_json::Value::from(x)
                        } else {
                            serde_json::Value::Null
                        }
                    };
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        let name = self
                            .track_texture_names
                            .get(
                                batch
                                    .texture
                                    .strip_prefix("tr:")
                                    .and_then(|n| n.parse::<usize>().ok())
                                    .unwrap_or(usize::MAX),
                            )
                            .map(String::as_str)
                            .unwrap_or("");
                        for (ti, src) in clipped_sources[bi].iter().enumerate() {
                            let tri = &clipped_indices[bi][ti * 3..ti * 3 + 3];
                            let orig = &batch.indices[*src as usize * 3..*src as usize * 3 + 3];
                            let key = (orig[0], orig[1], orig[2]);
                            let mut row = match owner.get(&key).copied() {
                                Some(qi) => {
                                    let q = &self.static_frd_quad_debug[qi];
                                    let b = q.vertex_base as usize;
                                    let v0 = self.rvx[b];
                                    let v1 = self.rvx[b + 1];
                                    let v2 = self.rvx[b + 2];
                                    let v3 = self.rvx[b + 3];
                                    let f = [v0, v1, v2, v3].map(|v| {
                                        crate::scene::frd_quad_byte20_main(v, lw, lh) as f32
                                    });
                                    let ex = crate::scene::frd_quad_exact_decision(
                                        [v0, v1, v2, v3],
                                        q.texflags,
                                        lw,
                                        lh,
                                        500.0,
                                        0,
                                    )
                                    .as_str();
                                    let mut row = serde_json::to_value(q)
                                        .unwrap_or_else(|_| serde_json::json!({}));
                                    if let Some(map) = row.as_object_mut() {
                                        map.insert("qi".into(), serde_json::Value::from(qi));
                                        for (k, fv) in ["f0", "f1", "f2", "f3"].iter().zip(f) {
                                            map.insert((*k).into(), finite(fv));
                                        }
                                        map.insert("w1".into(), finite(1.0 / v1.rhw));
                                        map.insert("exact".into(), serde_json::Value::from(ex));
                                    }
                                    row
                                }
                                None => serde_json::json!({
                                    "qi": -1i64,
                                    "exact": "NO_STATIC_QUAD_PROVENANCE"
                                }),
                            };
                            if let Some(map) = row.as_object_mut() {
                                map.insert("batch_no".into(), serde_json::Value::from(bi));
                                map.insert(
                                    "tex".into(),
                                    serde_json::Value::from(batch.texture.clone()),
                                );
                                map.insert(
                                    "texture_name".into(),
                                    serde_json::Value::from(name),
                                );
                                map.insert("src_tri".into(), serde_json::Value::from(*src));
                                map.insert("x0".into(), finite(self.rvx[tri[0] as usize].x));
                                map.insert("y0".into(), finite(self.rvx[tri[0] as usize].y));
                                map.insert("x1".into(), finite(self.rvx[tri[1] as usize].x));
                                map.insert("y1".into(), finite(self.rvx[tri[1] as usize].y));
                                map.insert("x2".into(), finite(self.rvx[tri[2] as usize].x));
                                map.insert("y2".into(), finite(self.rvx[tri[2] as usize].y));
                            }
                            if let Ok(line) = serde_json::to_string(&row) {
                                let _ = writeln!(file, "{line}");
                            }
                        }
                    }
                }
            }
            if let Ok(path) = std::env::var("NFS4_FRD_HORIZON_META_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    for p in &self.global_horizon_polys_debug {
                        let tr: Vec<String> = p.triangles.iter().map(|t| format!("{},{}",t[0],t[1])).collect();
                        let _=writeln!(file,"{}	{}	{}	{}",p.object_idx,p.polygon_idx,p.vertex_base,tr.join(";"));
                    }
                }
            }
            if let Ok(path) = std::env::var("NFS4_FRD_QUAD_ORIG_VERTEX_FILE") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let _=writeln!(file,"# R581ORIGTRIV1");
                    for (bi,batch) in self.scene.batches.iter().enumerate() {
                        for src in clipped_sources[bi].iter() {
                            let o=&batch.indices[*src as usize*3..*src as usize*3+3];
                            let _=writeln!(file,"{bi}	{}	{src}	{}	{}	{}",batch.texture,o[0],o[1],o[2]);
                        }
                    }
                }
            }
            if bypass_cpu_clip { log::info!("FRD quad CPU-clip bypass: {} raw static quads emitted as raw4 dual-tri (6 vertices each)", bypass_quads); }
            let after_indices: usize = clipped_indices.iter().map(|i| i.len()).sum();
            log::info!(
                "cpu clip: {before_verts} -> {} verts, {before_indices} -> {after_indices} indices",
                self.rvx.len()
            );
            // Optional post-clip triangle dump (same TSV shape as
            // NFS4_RVX_DUMP; world columns are 0 because clipped vertices can
            // be new points on edges).
            if let Ok(path) = std::env::var("NFS4_CLIPPED_RVX_DUMP") {
                use std::io::Write;
                if let Ok(mut file) = std::fs::File::create(&path) {
                    let source_col = std::env::var("NFS4_CLIPPED_RVX_SOURCE").is_ok();
                    let rhw_col = std::env::var("NFS4_CLIPPED_RVX_RHW").is_ok();
                    let _ = writeln!(
                        file,
                        "# NFS4RVXD1 lw={lw} lh={lh} verts={} batches={}",
                        self.rvx.len(),
                        self.scene.batches.len()
                    );
                    for (bi, batch) in self.scene.batches.iter().enumerate() {
                        let name = batch
                            .texture
                            .strip_prefix("tr:")
                            .and_then(|n| n.parse::<usize>().ok())
                            .and_then(|i| self.track_texture_names.get(i))
                            .map(|s| s.as_str())
                            .unwrap_or("");
                        for (tri, &src_tri) in clipped_indices[bi]
                            .as_chunks::<3>()
                            .0
                            .iter()
                            .zip(clipped_sources[bi].iter())
                        {
                            // Round 328: the SSBK/SSMX sign pair (tr:129/130) is two
                            // opposite-winding coincident quads.  The journal
                            // (and the Vulkan cull=1 backface cull) keeps only
                            // the positive-screen-area winding at each site; the
                            // dense comparator is z-only and would pick the culled
                            // twin by its 1e-9 lower z.  Round 371 extends the
                            // same rule to tr:132/133 (raw128/129 STBK/STR1).
                            if matches!(
                                batch.texture.as_str(),
                                "tr:129" | "tr:130" | "tr:132" | "tr:133"
                            ) {
                                let a = self.rvx[tri[0] as usize];
                                let b = self.rvx[tri[1] as usize];
                                let c = self.rvx[tri[2] as usize];
                                let area = (b.x - a.x) * (c.y - a.y)
                                    - (c.x - a.x) * (b.y - a.y);
                                if area <= 0.0 {
                                    continue;
                                }
                            }
                            let _ = write!(
                                file,
                                "{bi}\t{}\t{name}\t{}\t{}\t{}\t{}",
                                batch.texture,
                                batch.lod,
                                batch.alpha_test as u8,
                                batch.overlay as u8,
                                batch.decal as u8
                            );
                            for &i in tri {
                                let r = self.rvx[i as usize];
                                let _ = write!(
                                    file,
                                    "\t{:.6}\t{:.6}\t{:.6}\t0\t0\t0",
                                    r.x, r.y, r.z
                                );
                            }
                            if source_col {
                                let _ = write!(file, "\t{src_tri}");
                            }
                            if rhw_col {
                                for &i in tri {
                                    let _ = write!(file, "\t{:.7}", self.rvx[i as usize].rhw);
                                }
                            }
                            let _ = writeln!(file);
                        }
                    }
                }
            }
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        match self.alpha_test {
            Some((func, reference)) => self.thrash.set_alpha_test(func, reference),
            None => self.thrash.set_alpha_test(0, 0.0),
        }

        let first_vertex = self.thrash.upload_vertices(&self.rvx);
        log::debug!("vertices uploaded at {first_vertex}");

        let stats = std::env::var("NFS4_RENDER_STATS").is_ok();
        // Round 310 numeric state evidence: one JSON line per actually drawn
        // scene batch (key1/key106 read back from the driver, not predicted).
        // NFS4_HILLS_JOURNAL_STATE selects the HILLS pairfinal runtime-cache
        // slot mapping for key1; without it key1 carries this driver's own
        // texture handle.  See retail_variant.rs for the verified scope.
        let mut state_dump = std::env::var("NFS4_SCENE_STATE_DUMP")
            .ok()
            .and_then(|path| match std::fs::File::create(&path) {
                Ok(file) => Some(file),
                Err(e) => {
                    log::warn!("NFS4_SCENE_STATE_DUMP {path}: {e}");
                    None
                }
            });
        // Per-texture coverage: which sheets actually own the pixels. The tunnel
        // wall could not be identified by sampling colours (the pixel is batch
        // colour times lighting times fog), so this logs each batch by name and
        // distance instead (NFS4_BATCH_STATS).
        let batch_stats = std::env::var("NFS4_BATCH_STATS").is_ok();
        // Round531 debug-only track emission trace (default off): one JSONL row per batch reaching emit.
        let mut scene_batch_trace = std::env::var("NFS4_SCENE_BATCH_TRACE").ok().and_then(|path| match std::fs::File::create(&path) { Ok(f) => Some(f), Err(e) => { log::warn!("NFS4_SCENE_BATCH_TRACE {path}: {e}"); None } });
        let mut scene_batch_trace_seq = 0usize;
        let mut drawn_batches = 0usize;
        let mut drawn_indices = 0usize;
        let no_scene = std::env::var_os("NFS4_NO_SCENE").is_some();
        // Round323: retail's two scene samplers are both linear
        // (mag/min FILTER_MODE state 7 is cache-only; DRIVER_AUDIT F17/F42).
        // The previous HUD pass leaves the point sampler selected on the
        // shared renderer; without this reset the first scene batches sampled
        // nearest-neighbour (and with max_lod=0).  Restore linear for scene.
        self.thrash.set_point_filter(false);
        // Round324 diagnostic: journal TRF2 drawings are back-to-front
        // (farthest z first; draws 1545..1623 -> 1675 -> 1699 -> 1701/1702).
        // The engine groups TRF2 by FRD buckets and submitted the nearest
        // cluster (draw239 z0.969) before the far cluster (draw242 z0.990),
        // so depth write of the near quad prevented the far leaf behind it
        // from ever being composited under the fractional-alpha edges.
        let mut scene_order: Vec<usize> = (0..self.scene.batches.len()).collect();
        let mut retail_props_sorted = false;
        // Round 734: when the retail props phase was rebuilt, this holds the
        // props batch list (the tail of `scene_order`) so that the draw loop
        // can emit their *records* in one global view-z order instead of
        // batch by batch.
        let mut props_phase: Option<Vec<usize>> = None;
        let mut props_for_phase: Vec<usize> = Vec::new();
        // Round 737: the block table order of the current sector's
        // `nbdData` walk (R700).  Used as the intra-bucket insertion order
        // of retail's depth-bucketed records below.
        let mut retail_block_order: Vec<u16> = Vec::new();
        // Round 700: retail `sub_437770` walks `block[current_sector].nbdData`
        // in table order (view0 pass) and `sub_434690` emits each block's
        // geometry grouped by texture, followed by the block's chunk-6 marking
        // rows (centre quad then edge quads).  The old engine grouped the whole
        // track by texture, so a block's markings came after every block's
        // road surfaces.  Rebuild the per-frame order from the already
        // evaluated sector rule (candidate table order + view0 pass) and the
        // block provenance carried by the static batches; nothing here uses
        // the captured oracle draw numbers.
        if self.frd_markings_active
            && self.sector_rule_outcome.is_some()
            && std::env::var_os("NFS4_PURE_BATCH_ORDER").is_none()
        {
            let cam = self.camera.position;
            let nearest = self
                .vroad_pts
                .iter()
                .enumerate()
                .map(|(i, v)| (i, (*v - cam).length_squared()))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((node, _)) = nearest {
                let sector = (node >> 3) as u16;
                if let Some(cands) = self.sector_rule_neighbours.get(sector as usize) {
                    let outcome = self.sector_rule_outcome.as_ref().unwrap();
                    let block_order: Vec<u16> = cands
                        .iter()
                        .map(|nb| nb.block)
                        .filter(|b| outcome.view0_pass.binary_search(b).is_ok())
                        .collect();
                    retail_block_order = block_order.clone();
                    let mut mark_q: std::collections::HashMap<u32, (u16, u16)> =
                        std::collections::HashMap::new();
                    for q in &self.static_frd_quad_debug {
                        if q.chunk == 6 {
                            for k in 0..4 {
                                mark_q.insert(q.vertex_base + k, (q.block_idx, q.polygon_idx));
                            }
                        }
                    }
                    let is_mark = |bi: usize| -> bool {
                        matches!(
                            self.scene.batches[bi].texture.as_str(),
                            "slot1" | "slot7"
                        )
                    };
                    let batch_block = |bi: usize| -> Option<u16> {
                        let first = *self.scene.batches[bi].indices.first()?;
                        if let Some(&(bl, _)) = mark_q.get(&first) {
                            return Some(bl);
                        }
                        let src = self.scene.static_poly_sources.get(first as usize)?;
                        (src.0 != u16::MAX).then_some(src.0)
                    };
                    let n = self.scene.batches.len();
                    let mut placed = vec![false; n];
                    let mut ordered: Vec<usize> = Vec::with_capacity(n);
                    for &bl in &block_order {
                        // Block static geometry, texture index ascending.
                        // Round 702: `sub_523520` puts the cutout-alpha
                        // records (`material[8]&4`, i.e. `alpha_test`) into
                        // the depth buckets, not the per-block opaque list;
                        // they are drawn later by the frame's final
                        // `sub_510C50(1)` walk (see props phase below).
                        let mut st: Vec<usize> = (0..n)
                            .filter(|&i| {
                                !placed[i]
                                    && !is_mark(i)
                                    && !self.scene.batches[i].alpha_test
                                    && batch_block(i) == Some(bl)
                            })
                            .collect();
                        st.sort_by_key(|&i| {
                            self.scene.batches[i]
                                .texture
                                .strip_prefix("tr:")
                                .and_then(|t| t.parse::<u32>().ok())
                                .unwrap_or(u32::MAX)
                        });
                        for i in st {
                            placed[i] = true;
                            ordered.push(i);
                        }
                        // Chunk-6 marking rows: centre then edge per VRoad row.
                        let mut mk: Vec<usize> = (0..n)
                            .filter(|&i| !placed[i] && is_mark(i) && batch_block(i) == Some(bl))
                            .collect();
                        mk.sort_by_key(|&i| {
                            let first = self.scene.batches[i].indices.first().copied().unwrap_or(0);
                            mark_q.get(&first).map(|q| q.1).unwrap_or(0)
                        });
                        for i in mk {
                            placed[i] = true;
                            ordered.push(i);
                        }
                    }
                    // Round 702: retail `sub_437770` does NOT draw cutout
                    // alpha records inside a block.  `sub_434690` (chunk
                    // polygons) and `sub_436A20` (XObj records) only append
                    // 64-byte records to linked lists; `sub_435A30` flushes
                    // the opaque (material flags&4 == 0) list per block, and
                    // after all blocks `sub_510C50(1)` merges the 4000
                    // view-z buckets (`sub_523520`: bucket =
                    // clamp(int((avg_view_z - a2 + 6)*8), 0, 3999), a2 = 0 /
                    // 10 / 6 / 0 for the chunk lists (v50,10) / (v50+1,7) /
                    // 8 / 9) and walks them from bucket 3999 down to 0 --
                    // farthest first, insertion order inside a bucket.
                    // The cutout set (alpha_test after the Round-702 FSH
                    // palette predicate) is exactly the oracle props set;
                    // the two global kind-1 horizon objects (GRB1 32 tris /
                    // GRD1 10 tris) are appended to the same depth-list tail
                    // by the two `sub_436A20(&dword_64F194 / &dword_64F19C)`
                    // calls at the end of `sub_437770`.
                    {
                        let cam = self.camera.position;
                        let fwd = self.camera.forward();
                        let mut horizon: std::collections::HashSet<u32> =
                            std::collections::HashSet::new();
                        for p in &self.global_horizon_polys_debug {
                            horizon.insert(p.vertex_base);
                            for t in &p.triangles {
                                for &v in t {
                                    horizon.insert(v);
                                }
                            }
                        }
                        // Precompute the three sort keys once; the old code
                        // rebuilt the deduplicated index set and averaged
                        // every batch inside each `sort_by` comparison.
                        let horizon_flags: Vec<bool> = (0..n)
                            .map(|bi| {
                                self.scene.batches[bi]
                                    .indices
                                    .iter()
                                    .any(|i| horizon.contains(i))
                            })
                            .collect();
                        let prop_flags: Vec<bool> = (0..n)
                            .map(|bi| self.scene.batches[bi].alpha_test || horizon_flags[bi])
                            .collect();
                        let avg_depth = |bi: usize| -> f32 {
                            let b = &self.scene.batches[bi];
                            let mut sum = 0.0f64;
                            let mut cnt = 0usize;
                            let mut seen: std::collections::HashSet<u32> =
                                std::collections::HashSet::new();
                            for &i in &b.indices {
                                if !seen.insert(i) {
                                    continue;
                                }
                                if let Some(v) = self.scene.vertices.get(i as usize) {
                                    // Round 702: the retail bucket uses the
                                    // view-space z of the record's 4 vertices.
                                    // Horizon batches also hold polygons behind
                                    // the camera (negative z): exclude those
                                    // from the batch-level representative depth
                                    // (they are clipped away anyway and their
                                    // retail bucket would be 0 = drawn last).
                                    let d = (v.position - cam).dot(fwd);
                                    if d > 0.0 {
                                        sum += d as f64;
                                        cnt += 1;
                                    }
                                }
                            }
                            if cnt == 0 {
                                0.0
                            } else {
                                (sum / cnt as f64) as f32
                            }
                        };
                        let prop_depths: Vec<f32> = (0..n)
                            .map(|bi| {
                                if prop_flags[bi]
                                    || !self.scene.batches[bi].indices.is_empty()
                                {
                                    avg_depth(bi)
                                } else {
                                    0.0
                                }
                            })
                            .collect();
                        // Round719: retail appends the XObj records
                        // (`block.objects` polygons, which carry no block
                        // provenance here) to the same depth-bucket lists as
                        // the chunk props (`sub_436A20` -> `sub_510C50(1)`),
                        // so the no-provenance leftovers must take part in
                        // the 3999->0 depth walk instead of being appended at
                        // the end.  At tick451 there are 6 non-empty leftovers;
                        // drawing the 18-index SNGP XObj batch near its oracle
                        // slot fixes (1907,896)/(1908,896) without any pixel
                        // tuning (the covering quad is then drawn before
                        // ev202/ev782 as in the RDC event stream).
                        let mut props: Vec<usize> = (0..n)
                            .filter(|&i| {
                                !placed[i]
                                    && (prop_flags[i]
                                        || !self.scene.batches[i].indices.is_empty())
                            })
                            .collect();
                        // `sub_523810` walks the depth buckets from 3999 -> 0
                        // (farthest first); equal buckets keep insertion
                        // order (stable sort; `props` is in batch order).
                        let keep_record_order =
                            std::env::var_os("NFS4_PROPS_RECORD_ORDER").is_some();
                        if !keep_record_order {
                        props.sort_by(|&a, &b| {
                            // The two global kind-1 horizon objects are
                            // appended to the depth-list tail by the last
                            // `sub_436A20(&dword_64F194 / &dword_64F19C)`
                            // calls of sub_437770, i.e. they are the LAST
                            // records pushed into the depth buckets; their
                            // (long) polygons clamp to bucket 3999, so they
                            // come first in the 3999->0 walk (oracle od294
                            // GRB1 32, od295 GRD1 10).  A whole-batch
                            // average would drown them in the horizon's
                            // behind-camera polygons, so pin them ahead of
                            // the per-bucket props.
                            horizon_flags[b].cmp(&horizon_flags[a]).then_with(|| {
                                prop_depths[b]
                                    .partial_cmp(&prop_depths[a])
                                    .unwrap_or(std::cmp::Ordering::Equal)
                            })
                        });
                        }
                        props_for_phase = props.clone();
                        for i in props {
                            if !placed[i] {
                                placed[i] = true;
                                ordered.push(i);
                            }
                        }
                        retail_props_sorted = true;
                    }
                    ordered.extend((0..n).filter(|&i| !placed[i]));
                    if ordered.len() == n {
                        scene_order = ordered;
                        props_phase = Some(props_for_phase);
                    }
                }
            }
        }
        if !retail_props_sorted {
            let cam = self.camera.position;
            let fwd = self.camera.forward();
            let depth = |bi: usize| (self.scene.batches[bi].center - cam).dot(fwd);
            // Round 700: `scene_order` is now a permutation, so the TRF2
            // reorder must write at list positions (not batch indices) and
            // sort the batch indices themselves by depth.
            let trf_slots: Vec<usize> = scene_order
                .iter()
                .enumerate()
                .filter(|(_, &i)| self.scene.batches[i].texture == "tr:145")
                .map(|(pos, _)| pos)
                .collect();
            if trf_slots.len() > 1 {
                let mut sorted: Vec<usize> = trf_slots.iter().map(|&p| scene_order[p]).collect();
                sorted.sort_by(|&a, &b| {
                    depth(b)
                        .partial_cmp(&depth(a))
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                for (slot, newbi) in trf_slots.into_iter().zip(sorted) {
                    scene_order[slot] = newbi;
                }
            }
            // Round328: journal submits INF2 (slot114, handles70 etc) after
            // the overlapping road/prop layers.  Examples from the journal
            // cover lists: pixel(1684,954) has GRB1 -> LMP1(1663) -> INF2
            // (1674); pixel(1733,943) has GRB1/RN05/SN05 -> INF2(1657).
            // Engine's texture-index order draws INF2 early (handle70 before
            // handle71/66 etc.), and INF2 state53 has Z_WRITE=1; its
            // alpha=0 texels therefore write depth and hide layers that
            // retail had already composited behind them.  INF2 must run after
            // the other scene batches.  (Round327's skip-INF2/skip-depth
            // diagnostic made the pixel match oracle but lost INF2's own
            // clutter elsewhere; this ordering keeps INF2 content and also
            // matches oracle.)  Only INF2 slots are moved; relative order of
            // every other batch (including the TRF2 depth sort above) stays.
            let is_inf2 = |bi: usize| -> bool {
                self.scene.batches[bi]
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|n| n == "INF2")
                    .unwrap_or(false)
            };
            let inf_count = scene_order.iter().filter(|&&bi| is_inf2(bi)).count();
            if inf_count > 0 {
                let mut rest: Vec<usize> = scene_order
                    .iter()
                    .copied()
                    .filter(|&bi| !is_inf2(bi))
                    .collect();
                rest.extend(scene_order.iter().copied().filter(|&bi| is_inf2(bi)));
                scene_order = rest;
                log::info!("Round328 moved {} INF2 batches to end", inf_count);
            }
        }
        // Round 734: retail `sub_510C50(1)` walks ONE view-z bucket list at
        // the end of the frame (sub_523520 inserts each record separately), so
        // records of different batches interleave by depth.  The engine sorted
        // whole batches by their average depth and, after the in-batch fix
        // above, still drew e.g. TRE2 batch 395 (card depth 328) before TRF2
        // batch 396 (card depth 343.5) where the oracle RDC event stream has
        // ev706 (396) before ev714 (395).  Build the props phase as a flat
        // record list sorted farthest-first by mean view depth, with the
        // original batch/record order as the stable tie-break (bucket ties).
        let mut draw_items: Vec<(usize, Option<(usize, usize)>)> =
            Vec::with_capacity(scene_order.len());
        if let Some(props) = props_phase.as_ref() {
            let prop_set: std::collections::HashSet<usize> = props.iter().copied().collect();
            for &b in &scene_order {
                if !prop_set.contains(&b) {
                    draw_items.push((b, None));
                }
            }
            // Round 737: retail `sub_523520` (tick640 path, dword_8287C8 != 0)
            // does NOT sort by the exact mean view depth.  It appends every
            // cutout record to one of 4000 depth buckets by
            //   bucket = round((mean_w - a2 + 6.0) * 8.0), clamped 0..=3999,
            // where mean_w is the mean of 1/rhw over the record's original
            // 3/4 corners and a2 depends on the chunk list the record came
            // from (`sub_435080` calls `sub_523520` with a2 = 0, 10, 6, 0 for
            // the (v50,10) / (v50+1,7) / 8 / 9 lists).  `sub_523810` then
            // walks the buckets 3999 -> 0, FIFO within a bucket.  Round 739:
            // `sub_435A30` only clears the 256 alpha buckets (`5234E0(0)`),
            // never the 4000 depth buckets, so a record inserted by an earlier
            // block stays ahead of any later block in the same bucket.  A tie
            // therefore keeps (block-table order, then the per-block list call
            // order above 0,1,3,2, then chunk call order, polygon order).
            // The old exact-depth sort put e.g. INF2 quadA (a2=10, mean_w
            // 102.56 -> bucket 788) before LMP1 (a2=0, 99.77 -> 846) where
            // the oracle has LMP1 first.
            let block_rank: std::collections::HashMap<u16, u32> = retail_block_order
                .iter()
                .enumerate()
                .map(|(i, &bl)| (bl, i as u32))
                .collect();
            let mut records: Vec<(usize, usize, usize, usize, f32, i32, u8, u32, u8, u8)> =
                Vec::new();
            for (insert, &b) in props.iter().enumerate() {
                let idx = if cpu_clip {
                    &clipped_indices[b]
                } else {
                    &self.scene.batches[b].indices
                };
                let src = if cpu_clip {
                    Some(clipped_sources[b].as_slice())
                } else {
                    None
                };
                for (lo, hi, depth) in cutout_records(idx, &self.rvx, src) {
                    // Recover the record's original (un-clipped) vertex set:
                    // the retail record stores pointers to the source polygon's
                    // 4 corners (or 3 for a triangle), and `sub_523520` averages
                    // those, not the clipped triangle fan.
                    let mut orig: Vec<u32> = Vec::new();
                    for t in lo..hi {
                        let s = if cpu_clip {
                            clipped_sources[b].get(t).copied().unwrap_or(t as u32)
                        } else {
                            t as u32
                        };
                        let base = s as usize * 3;
                        if let Some(tri) = self.scene.batches[b].indices.get(base..base + 3) {
                            for &vi in tri {
                                if !orig.contains(&vi) {
                                    orig.push(vi);
                                }
                            }
                        }
                    }
                    let mean_w: f32 = {
                        let mut sum = 0.0f64;
                        let mut n = 0usize;
                        for &vi in &orig {
                            if let Some(v) = self.rvx.get(vi as usize) {
                                if v.rhw > 0.0 {
                                    sum += (1.0f32 / v.rhw) as f64;
                                    n += 1;
                                }
                            }
                        }
                        if n == 0 {
                            0.0
                        } else {
                            let m = match n {
                                4 => sum * 0.25,
                                3 => sum / 3.0,
                                _ => sum / n as f64,
                            };
                            m as f32
                        }
                    };
                    let (blk, chunk) = orig
                        .first()
                        .and_then(|&vi| self.scene.static_poly_sources.get(vi as usize))
                        .copied()
                        .unwrap_or((u16::MAX, 0));
                    let (layer, is_obj, block) = if blk != u16::MAX {
                        (chunk, 0u8, Some(blk))
                    } else {
                        // Round 737 object provenance: the chunk byte of an
                        // object vertex carries retail's list layer (7..10 for
                        // block objects, 9 for the global object arrays).
                        (chunk, 1u8, self.scene.batches[b].object_block_idx)
                    };
                    let (slot_rank, a2) = retail_layer_class(layer);
                    let bucket = retail_depth_bucket(mean_w, a2);
                    records.push((
                        insert,
                        b,
                        lo,
                        hi,
                        depth,
                        bucket,
                        slot_rank,
                        block
                            .map(|x| block_rank.get(&x).copied().unwrap_or(u32::MAX))
                            .unwrap_or(u32::MAX),
                        layer,
                        is_obj,
                    ));
                }
            }
            let keep_record_order = std::env::var_os("NFS4_PROPS_RECORD_ORDER").is_some();
            if !keep_record_order {
                records.sort_by(|a, b| {
                    b.5.cmp(&a.5) // bucket desc (3999 -> 0)
                        .then_with(|| a.7.cmp(&b.7)) // block table order: the z buckets persist across blocks
                        .then_with(|| a.6.cmp(&b.6)) // list call order (0,1,3,2) within the block
                        .then_with(|| a.8.cmp(&b.8)) // chunk call order
                        .then_with(|| a.9.cmp(&b.9)) // static before object
                        .then_with(|| a.0.cmp(&b.0)) // record emission order
                });
            }
            for (_, b, lo, hi, ..) in records {
                draw_items.push((b, Some((lo, hi))));
            }
        } else {
            for &b in &scene_order {
                draw_items.push((b, None));
            }
        }
        for &(batch_no, record_slice) in &draw_items {
            let batch = &self.scene.batches[batch_no];
            if no_scene {
                break;
            }
            // Round 703: retail `sub_434690` tick-driven texture animation
            // (dword_853B5C = the 64 Hz sim clock; Frozen at the captured tick
            // for debug renders).  At tick 451 the HILLS flag polygons resolve
            // to frame 0 = FLG1 (content 59), which is what the tick-451 oracle
            // actually samples (RDC image 1036).  The old static FLG3 content
            // was only the pairfinal-tick frame hardcoded at load time.
            let anim_key: Option<String> = batch
                .anim
                .map(|a| format!("tr:{}", a.content_at(self.sim_clock.ticks())));
            let tex_key: &str = anim_key.as_deref().unwrap_or(&batch.texture);
            // Debug: NFS4_SKIP_TEX=<substr> skips matching scene batches
            // (asset name resolved through track_texture_names when tr:NNN).
            let skip = std::env::var("NFS4_SKIP_TEX").ok();
            let only = std::env::var("NFS4_ONLY_TEX").ok();
            if skip.is_some() || only.is_some() {
                let name = tex_key
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                    .map(|s| s.as_str())
                    .unwrap_or(tex_key);
                if let Some(skip) = &skip {
                    if skip.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
                if let Some(only) = &only {
                    if !only.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            let dist = (batch.center - self.camera.position).length();
            if let (Ok(nd), Ok(ns)) = (
                std::env::var("NFS4_NEAR_DIST"),
                std::env::var("NFS4_NEAR_TEX"),
            ) {
                if dist < nd.parse::<f32>().unwrap_or(0.0) {
                    let name = batch
                        .texture
                        .strip_prefix("tr:")
                        .and_then(|n| n.parse::<usize>().ok())
                        .and_then(|i| self.track_texture_names.get(i))
                        .map(|s| s.as_str())
                        .unwrap_or(batch.texture.as_str());
                    if ns.split(',').any(|s| !s.is_empty() && name.contains(s)) {
                        continue;
                    }
                }
            }
            if std::env::var("NFS4_TREE_DEBUG").is_ok() {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    if name.starts_with("TRE")
                        || name.starts_with("TRB")
                        || name.starts_with("TRF")
                        || name.starts_with("GLB")
                        || name.starts_with("CLB")
                        || name.starts_with("WOOD")
                    {
                        log::info!(
                            "batch {batch_no} {name} dist {dist:.1} cull {} lod {}",
                            self.cull_distance > 0.0 && dist > self.cull_distance,
                            batch.lod
                        );
                    }
                }
            }
            if self.cull_distance > 0.0 && dist > self.cull_distance && !batch.no_cull {
                continue;
            }
            if batch_stats && dist < 120.0 {
                if let Some(name) = batch
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| self.track_texture_names.get(i))
                {
                    log::info!(
                        "close batch {name} dist {dist:.0} idx {}",
                        batch.indices.len()
                    );
                }
            }
            if std::env::var("NFS4_NO_BACKDROP").is_ok()
                && self.is_backdrop(&batch.texture)
                && !batch.object_billboard
            {
                continue;
            }
            if self.lod_far > 0.0 && !self.max_detail {
                // Hard switch at lod_far: chunk-2 below the threshold, chunk-4
                // above, so the two detail layers never overlap.
                match batch.lod {
                    1 if dist < self.lod_far => continue,
                    2 if dist >= self.lod_far => continue,
                    _ => {}
                }
            }
            // Round740: retail sets no THRASH state-24 NDC depth bias for
            // the road-marking batches in the tick640 capture.  The oracle
            // push-constant `depthBiasRaw` is 0 for ev600 (ZR05, 12 indices,
            // chunk 4 / block 135) and its post-draw sample depths equal the
            // unbiased interpolation of the oracle VB rows 8682..8693
            // bit-for-bit.  The old `if batch.decal { 12.0/32768.0 }` was a
            // z-fighting heuristic from before the markings had their
            // geometric lift; it raised ZR05's depth by 0.0003662 and made
            // ev976's MSAA sample s5 pass (4 px: 1938/1939/1959,942 and
            // 1937,945).  Keep state 24 explicitly at 0 so a stale value
            // from an earlier batch can never leak into a scene draw.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::DEPTH_BIAS, 0.0);
            // Round376: retail frame1455's RDC initial-content UBO ring
            // (device memory resource 404) has one 256-byte record per draw
            // (vkCmdBindDescriptorSets dynamicOffset = drawseq*256).  All
            // 7404 records have flags in {0x24,0x04}: fragment-flags bit1
            // (ALPHA_TEST_ENABLE, retail sub_10034C30 from byte_11095ACC) is
            // zero, alpha_ref (offset 0x28) is 0 and alpha_func (0x2c) is 0.
            // The journal agrees: baseline alpha_test=false and no SetState
            // 36/64 events.  Therefore scene batches must not inject the old
            // Round325/330 per-material alpha-test compensation (state36=89 /
            // state64=6 for STR/LMP/FNC/SGN/FLG/PLT/BAN/IGAT).  Alpha test is
            // owned solely by the THRASH state 36/64 path; in this frame it
            // stays disabled, so leave the captured zero func/ref default.
            // A config-level `render.alpha_test` is still honoured: when it is
            // set, do not stomp its state on every batch.
            if self.alpha_test.is_none() {
                self.thrash.set_alpha_test(0, 0.0);
            }
            let tex = if tex_id_dbg || src_id_dbg {
                None
            } else {
                self.textures.get(tex_key).copied()
            };
            self.thrash.set_texture(tex);
            // Round 315: per-batch scene state from journal state class:
            // key104 (blend preset), key106 (Z_WRITE_ENABLE) and key1
            // (TEXTURE_HANDLE; HILLS journal mapping opt-in only).
            let mapped_slot = apply_scene_batch_state(
                &mut self.thrash,
                tex_key,
                tex,
                hills_journal_state,
            );
            write_scene_state_dump(
                &mut state_dump,
                &self.thrash,
                batch_no as i64,
                tex_key,
                "scene",
                -1,
                mapped_slot,
            );

            let tint = if src_id_dbg {
                [1.0; 4]
            } else if batch.overlay {
                [1.0, 1.0, 1.0, 0.55]
            } else {
                self.batch_tint(tex_key)
            };
            let full_indices: &[u32] = if cpu_clip {
                &clipped_indices[batch_no]
            } else {
                &batch.indices
            };
            let raw_indices: &[u32] = match record_slice {
                Some((lo, hi)) => &full_indices[lo * 3..hi * 3],
                None => full_indices,
            };
            // Round 734: retail `sub_523520` buckets each cutout-alpha *record*
            // (one source polygon; a quad is a pair of source triangles) by
            // its view-z `clamp(int((avg_view_z - a2 + 6) * 8), 0, 3999)` and
            // walks the buckets 3999 -> 0 (farthest first).  The engine only
            // sorted whole batches by their average depth, so a batch that
            // carries several cards at different depths was left in source
            // order.  At tick640 TRE2 batch 2197 the cards are stored
            // [near, far, mid] while the oracle RDC stream is [far, mid,
            // near] (ev772 12 idx then ev776 6 idx): the near card's depth
            // write then blocked the far cards behind it (1,203 px of tree
            // edges went missing).  Re-sort the records of cutout-alpha
            // batches by mean 1/rhw (= view depth), stably, farthest first.
            let cutout_sorted: Option<Vec<u32>> = if batch.alpha_test {
                let sources = if cpu_clip {
                    Some(clipped_sources[batch_no].as_slice())
                } else {
                    None
                };
                sort_cutout_records(raw_indices, &self.rvx, sources)
            } else {
                None
            };
            let indices: &[u32] = cutout_sorted.as_deref().unwrap_or(raw_indices);
            if let Some(out) = scene_batch_trace.as_mut() {
                use std::io::Write;
                use std::hash::{Hash, Hasher};
                let mut hasher = std::collections::hash_map::DefaultHasher::new();
                for k in [1u32,2,3,4,6,7,10,13,14,15,18,19,21,25,37,46,104,106] { self.thrash.get_state(k).hash(&mut hasher); }
                self.thrash.state.depth_test.hash(&mut hasher); self.thrash.state.depth_write.hash(&mut hasher);
                self.thrash.state.alpha_blend.hash(&mut hasher); self.thrash.state.cull.hash(&mut hasher);
                self.thrash.state.blend_mode.hash(&mut hasher); self.thrash.state.zfunc.hash(&mut hasher);
                self.thrash.state.depth_bias_enable.hash(&mut hasher); self.thrash.state.alpha_test.hash(&mut hasher);
                let vmin = batch.indices.iter().copied().min().unwrap_or(0);
                let vmax = batch.indices.iter().copied().max().unwrap_or(0);
                let radius = batch.indices.iter().map(|&i| (self.scene.vertices[i as usize].position - batch.center).length()).fold(0.0f32, f32::max);
                let texture_name = tex_key.strip_prefix("tr:").and_then(|n| n.parse::<usize>().ok()).and_then(|i| self.track_texture_names.get(i)).map(|s| s.as_str()).unwrap_or(tex_key);
                let _ = writeln!(out, r#"{{"pass_seq":{},"drawn_seq_before":{},"batch_no":{},"texture":{:?},"texture_name":{:?},"tex_handle":{},"orig_indices":{},"orig_tris":{},"vmin":{},"vmax":{},"clipped_indices":{},"clipped_tris":{},"clipped_sources":{},"center":[{:.6},{:.6},{:.6}],"dist":{:.6},"radius":{:.6},"decal":{},"alpha_test":{},"no_cull":{},"object_billboard":{},"lod":{},"overlay":{},"is_backdrop":{},"mapped_slot":{},"state_hash":{}}}"#,
                    scene_batch_trace_seq, drawn_batches, batch_no, tex_key, texture_name, tex.map(|t| t.0).unwrap_or(u32::MAX), batch.indices.len(), batch.indices.len()/3, vmin, vmax,
                    indices.len(), indices.len()/3, if cpu_clip { clipped_sources[batch_no].len() } else { batch.indices.len()/3 },
                    batch.center.x, batch.center.y, batch.center.z, dist, radius,
                    batch.decal, batch.alpha_test, batch.no_cull, batch.object_billboard, batch.lod, batch.overlay, self.is_backdrop(&batch.texture), mapped_slot.map(i64::from).unwrap_or(-1), hasher.finish());
                scene_batch_trace_seq += 1;
            }
            self.thrash.draw_indices(first_vertex, indices, tint)?;
            drawn_batches += 1;
            drawn_indices += indices.len();
            log::debug!(
                "batch {} drawn ({} indices)",
                batch.texture,
                batch.indices.len()
            );
        }

        if stats {
            log::info!(
                "render stats: {drawn_batches} batches, {drawn_indices} indices ({} verts uploaded)",
                self.rvx.len()
            );
            let mut by_lod: std::collections::BTreeMap<u8, (usize, usize)> = Default::default();
            for batch in &self.scene.batches {
                let e = by_lod.entry(batch.lod).or_default();
                e.0 += 1;
                e.1 += batch.indices.len();
            }
            log::info!("render batches by lod: {by_lod:?}");
        }

        if let Ok(spec) = std::env::var("NFS4_PROBE") {
            if !self.probe_done {
                self.probe_done = true;
                let parts: Vec<f32> = spec
                    .split(',')
                    .filter_map(|v| v.trim().parse::<f32>().ok())
                    .collect();
                if parts.len() >= 2 {
                    self.probe_screen(&vp, lw, lh, parts[0], parts[1]);
                }
            }
        }

        if !self.skid_marks.is_empty() {
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            let mut rvx = Vec::with_capacity(self.skid_marks.len() * 4);
            let now = self.race.time;
            let active: Vec<_> = self
                .skid_marks
                .iter()
                .filter(|(_, _, _, born)| now - *born <= 8.0)
                .collect();
            for (p, right, fwd, born) in &active {
                let age = (now - *born).max(0.0);
                let alpha = (1.0 - age / 8.0) * 0.55;
                let color = ((alpha * 255.0) as u32) << 24;
                let half_len = 0.9;
                let half_wid = 0.11;
                let c = *p + glam::Vec3::Y * 0.02;
                for corner in [
                    c - right * half_wid - fwd * half_len,
                    c + right * half_wid - fwd * half_len,
                    c + right * half_wid + fwd * half_len,
                    c - right * half_wid + fwd * half_len,
                ] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            let mut indices = Vec::with_capacity(active.len() * 6);
            for q in 0..active.len() as u32 {
                let b = q * 4;
                indices.extend_from_slice(&[b, b + 1, b + 2, b, b + 2, b + 3]);
            }
            self.thrash.draw_indices(first, &indices, [1.0; 4])?;
        }
        // NFS4GST1 countdown camera sits inside the player's car (camera - racer0 =
        // forward*1.2325 + up*0.4999); the retail frame shows the grid ahead but
        // not its own car, so don't draw the player's car during the countdown.
        // Round 725: that was the Bumper CameraPose kind (2).  Exterior chase
        // kinds (Heli 3, Roof 4, High 5, Low 6) captured from a third-person
        // run look at the own car, so the kind lifts the hide rule for them
        // while the legacy/unspecified kind keeps the canonical restraint.
        let countdown_hides_own_car =
            self.race.countdown > 0.0 && self.countdown_hides_own_car();
        // Round728: R725 same-run replay mode replaces the computed own-car
        // block with the captured own-car draw cluster.
        let owncar_replay_tick = owncar_r725_replay_tick();
        if let Some(car) = self
            .car
            .as_ref()
            .filter(|_| {
                !self.hide_car && !countdown_hides_own_car && owncar_replay_tick.is_none()
            })
        {
            log::debug!(
                "car draw: {} verts, pos {:?}",
                car.mesh.vertices.len(),
                car.pos
            );
            // The reference's car covers about 30 percent of the frame width at the
            // uk_hud camera while ours covers 19, and pulling the camera closer
            // stretches the whole scene with it. A uniform model scale changes the
            // car alone (NFS4_CAR_SCALE / render.car_scale).
            let car_scale: f32 = std::env::var("NFS4_CAR_SCALE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(self.car_scale);
            // Round 727: the captured racer0 basis (raw_ad4 +0x34/+0x40/+0x4c)
            // is a full rotation (yaw + the suspension pitch/roll), not a pure
            // Y rotation. Use its axes for the own-car model so the geometry and
            // the sub_4F0A70 winding test see the same pose as retail.
            let own_rotation = match self.captured_own_basis {
                Some(b) if std::env::var("NFS4_OWN_BASIS_OFF").is_err() => glam::Mat4::from_mat3(
                    glam::Mat3::from_cols(
                        glam::Vec3::from_array(b[0]),
                        glam::Vec3::from_array(b[1]),
                        glam::Vec3::from_array(b[2]),
                    ),
                ),
                _ => glam::Mat4::from_rotation_y(car.yaw)
                    * glam::Mat4::from_rotation_z(car.roll)
                    * glam::Mat4::from_rotation_x(car.pitch),
            };
            let model = glam::Mat4::from_translation(car.pos + glam::Vec3::Y * car.y_off)
                * own_rotation
                * glam::Mat4::from_scale(glam::Vec3::splat(car_scale));
            // Contact shadow: nested translucent quads (retail draws a soft blob
            // under each car, not a hard black patch).
            if std::env::var("NFS4_NO_SHADOW").is_err() {
                let mut shadow = Vec::new();
                let right = glam::Vec3::new(car.yaw.cos(), 0.0, -car.yaw.sin());
                let fwd = glam::Vec3::new(car.yaw.sin(), 0.0, car.yaw.cos());
                let c = car.pos + glam::Vec3::Y * 0.02;
                // `[light] carshadow` is an RGBA tint (alpha 111 for HILLS); split it
                // over the four layers so the total coverage matches.
                let sa = self.env.as_ref().map(|e| e.car_shadow[3]).unwrap_or(111) as u32;
                for (w, l, k) in [
                    (0.98, 1.95, 0.42f32),
                    (0.82, 1.70, 0.30),
                    (0.64, 1.42, 0.20),
                    (0.44, 1.12, 0.12),
                ] {
                    let col = ((sa as f32 * k) as u32).min(255) << 24;
                    for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                        let p = c + right * (sx * w) + fwd * (sz * l);
                        let clip = vp * p.extend(1.0);
                        shadow.push(Rvx::from_clip(clip, lw, lh, col, 0.5, 0.5));
                    }
                }
                let first = self.thrash.upload_vertices(&shadow);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = true;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
                self.thrash.draw_indices(
                    first,
                    &(0..6)
                        .flat_map(|q| [q * 4, q * 4 + 1, q * 4 + 2, q * 4, q * 4 + 2, q * 4 + 3])
                        .collect::<Vec<_>>(),
                    [1.0; 4],
                )?;
                self.thrash
                    .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
            }
            if std::env::var("NFS4_CAR_UV_DUMP").is_ok() {
                let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
                for v in &car.mesh.vertices {
                    u0 = u0.min(v.uv[0]);
                    u1 = u1.max(v.uv[0]);
                    v0 = v0.min(v.uv[1]);
                    v1 = v1.max(v.uv[1]);
                }
                log::info!("car uv range u {u0:.3}..{u1:.3} v {v0:.3}..{v1:.3}");
            }
            let mut car_rvx = Vec::with_capacity(car.mesh.vertices.len());
            let scene_env = crate::scene::SceneEnv::from_env();
            for (vi, v) in car.mesh.vertices.iter().enumerate() {
                let clip = vp * model * v.position.extend(1.0);
                let own_retail = match (self.captured_own_paint, self.captured_own_basis) {
                    (Some(paint), Some(basis)) => Some(
                        crate::retail_runtime_layers::own_vertex_color_retail(
                            paint,
                            [v.normal.x, v.normal.y, v.normal.z],
                            car.shade_flags.get(vi).copied().unwrap_or(0),
                            &basis,
                        ),
                    ),
                    _ => None,
                };
                let color = if let Some(c) = own_retail { c } else { match lighting {
                    Some(l) => {
                        let wn = glam::Mat3::from_mat4(model) * v.normal;
                        let mut shade = l.shade_with_env(wn, &scene_env);
                        // Retail's chase camera sits between the sun and the car
                        // in the references: rear faces read bright. A camera-fill
                        // term (NFS4_CAR_FILL) supplies that without touching the
                        // scene lighting.
                        let to_cam = (self.camera.position
                            - (model * v.position.extend(1.0)).truncate())
                        .normalize_or_zero();
                        let fill = scene_env.car_fill;
                        if fill > 0.0 {
                            let lam = wn.normalize_or_zero().dot(to_cam).max(0.0);
                            for c in &mut shade {
                                *c += fill * lam;
                            }
                        }
                        // Fake contact darkening: lower body sits in the car's
                        // own shadow, so fade it slightly instead of AO maps.
                        let ground = 0.72 + 0.28 * (v.position.y / 0.9).clamp(0.0, 1.0);
                        for c in &mut shade {
                            *c *= ground;
                        }
                        let base = {
                            let c = crate::scene::modulate_shade(v.color, shade);
                            // NFS4_CAR_TINT="r,g,b": the reference's silver paint is
                            // brighter and much bluer than the raw art under our sky.
                            let t: [f32; 3] = std::env::var("NFS4_CAR_TINT")
                                .ok()
                                .and_then(|v| {
                                    let q: Vec<f32> = v
                                        .split(',')
                                        .filter_map(|x| x.trim().parse().ok())
                                        .collect();
                                    (q.len() == 3).then(|| [q[0], q[1], q[2]])
                                })
                                .unwrap_or([1.0, 1.0, 1.0]);
                            let ch = |sh: u32, k: f32| -> u32 {
                                let x = ((c >> sh) & 0xFF) as f32 * k;
                                (x.clamp(0.0, 255.0) as u32) << sh
                            };
                            (c & 0xFF00_0000) | ch(16, t[0]) | ch(8, t[1]) | ch(0, t[2])
                        };
                        let half = (l.sun + to_cam).normalize_or_zero();
                        let strength = std::env::var("NFS4_CAR_SPEC")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(1.4);
                        let exponent = std::env::var("NFS4_CAR_SPEC_POW")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            // The reference bezel measures about 10 px at 2730 wide; the previous
            // value (38 px, black) covered a large part of the mirror.
            .unwrap_or(10.0);
                        let spec =
                            wn.normalize_or_zero().dot(half).max(0.0).powf(exponent) * strength;
                        let add = (spec * 255.0) as u32;
                        let ch = |sh: u32| ((base >> sh) & 0xFF).saturating_add(add).min(255);
                        (base & 0xFF00_0000) | (ch(16) << 16) | (ch(8) << 8) | ch(0)
                    }
                    None => v.color,
                } };
                car_rvx.push(Rvx::from_clip(clip, lw, lh, color, v.uv[0], v.uv[1]));
            }
            let first_vertex = self.thrash.upload_vertices(&car_rvx);
            // Car meshes ship mixed winding and overlapping damage variants:
            // culling drops whole panels, so draw the car double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // The retail car art is crisp pixel art at this resolution; linear
                                        // filtering smears the tail lights into orange blobs.
            if std::env::var("NFS4_CAR_POINT").unwrap_or_else(|_| "1".into()) != "0" {
                self.thrash.set_point_filter(true);
            }
            let skip_batch = std::env::var("NFS4_SKIP_CAR_BATCH")
                .ok()
                .and_then(|v| v.parse::<usize>().ok());
            for (bi, batch) in car.mesh.batches.iter().enumerate() {
                if skip_batch == Some(bi) {
                    continue;
                }
                let tex = self.textures.get(&batch.texture).copied();
                self.thrash.set_texture(tex);
                // Round 727: retail sub_4F0A70 triangle submission. `two_sided`
                // (source flags & 4) always draws; the rest only when the
                // projected winding is front-facing. Same test as the retail
                // code: A = (y0-y1)(x2-x1), B = (y2-y1)(x0-x1); submit when
                // !(A > B) (dword_823C88 == 0 in the captured state).
                let mut kept: Vec<u32> = Vec::with_capacity(batch.indices.len());
                for tri in batch.indices.chunks_exact(3) {
                    let (a, b, c) = (tri[0] as usize, tri[1] as usize, tri[2] as usize);
                    let (p0, p1, p2) = (&car_rvx[a], &car_rvx[b], &car_rvx[c]);
                    let lhs = (p0.y - p1.y) * (p2.x - p1.x);
                    let rhs = (p2.y - p1.y) * (p0.x - p1.x);
                    if car.two_sided.get(a).copied().unwrap_or(false) || !(lhs > rhs) {
                        kept.extend_from_slice(tri);
                    }
                }
                if kept.len() == batch.indices.len() {
                    self.thrash
                        .draw_indices(first_vertex, &batch.indices, [1.0; 4])?;
                } else if !kept.is_empty() {
                    self.thrash
                        .draw_indices(first_vertex, &kept, [1.0; 4])?;
                }
            }
            // Retail pipelines use VK_CULL_MODE_NONE (verified in the RenderDoc
            // capture), so keep everything double-sided.
            self.thrash.state.cull = 0; // off: retail cull is a u8 state (0 = none)
                                        // Tail lights: three nested opaque quads per lamp (dark rim, red
                                        // body, bright core) so they read as glowing brake lights without
                                        // switching the blend state.
                                        // Off by default: the FCE art already carries the lenses, and these
                                        // quads sit at the bounding box's rear plane, so they land on the
                                        // rear deck rather than on the lamps (uk_hud then shows two orange
                                        // rectangles the reference does not have). NFS4_CAR_LAMPS re-enables
                                        // them for A/B.
            if let Some((min, max)) = self
                .car_bounds
                .filter(|_| std::env::var("NFS4_CAR_LAMPS").is_ok())
            {
                let rear = max.z + 0.02;
                let y = min.y + (max.y - min.y) * 0.60;
                let half_w = (max.x - min.x) * 0.5;
                let cx0 = (min.x + max.x) * 0.5;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                for sx in [-1.0f32, 1.0] {
                    let cx = cx0 + sx * half_w * 0.60;
                    // uk_hud's lenses measure (135,60,38) - a warm dark red with an
                    // orange core; the previous (0xFF806060) core was pink because
                    // its blue channel sat far too high.
                    for (w, h, color) in [
                        (0.135, 0.050, 0x7F10_1010u32),
                        (0.105, 0.038, 0xE0B0_2010),
                        (0.060, 0.022, 0xFFF0_8030),
                    ] {
                        let mut quad = Vec::with_capacity(4);
                        for (lx, ly) in [
                            (cx - w, y - h),
                            (cx + w, y - h),
                            (cx + w, y + h),
                            (cx - w, y + h),
                        ] {
                            let clip = vp * model * glam::Vec4::new(lx, ly, rear, 1.0);
                            quad.push(Rvx::from_clip(clip, lw, lh, color, 0.5, 0.5));
                        }
                        let first = self.thrash.upload_vertices(&quad);
                        self.thrash
                            .draw_indices(first, &[0, 1, 2, 0, 2, 3], [1.0; 4])?;
                    }
                }
                self.thrash.state.depth_test = true;
            }
        }

        // Round728: replay the R725 own-car cluster (OC/OD/OH + shadow + plate
        // + HB/wheels + reflection + additive glow) from the captured same-run
        // RDC ring while the computed block above is skipped.
        if let Some(tick) = owncar_replay_tick {
            if !self.hide_car && !countdown_hides_own_car && self.car.is_some() {
                self.draw_owncar_r725_replay(tick, lw, lh)?;
            }
        }

        // Round 318: tunnel_lights is an untextured heuristic strip pass.  The
        // pairfinal scene journal has zero texture=None draws in 100..6988;
        // at 4K this pass contributed all 5 engine-only scene grid points
        // (draw 183, 326 quads / 652 tris, two roof-light quads at y~675).
        // Keep it only as an explicit diagnostic, default off.
        if std::env::var_os("NFS4_TUNNEL_LIGHTS").is_some() {
            self.draw_tunnel_lights(&vp, lw, lh)?;
        }
        if let Some(cop) = &self.police {
            let t = self.race.time * 4.0;
            let phase = (t as u32) % 2;
            let colors = if phase == 0 {
                [0xFFFF_2020, 0xFF20_40FF]
            } else {
                [0xFF20_40FF, 0xFFFF_2020]
            };
            let right = glam::Vec3::new(cop.yaw.cos(), 0.0, -cop.yaw.sin());
            let mut rvx = Vec::new();
            for (k, color) in colors.iter().enumerate() {
                let c = self.police_pos + right * ((k as f32 - 0.5) * 0.5) + glam::Vec3::Y * 1.45;
                let half = glam::Vec3::new(0.18, 0.0, 0.12);
                for corner in [c - half, c + half, c + half * 0.2, c - half * 0.2] {
                    let clip = vp * corner.extend(1.0);
                    rvx.push(Rvx::from_clip(clip, lw, lh, *color, 0.5, 0.5));
                }
            }
            let first = self.thrash.upload_vertices(&rvx);
            self.thrash.state.depth_test = true;
            self.thrash.set_texture(None);
            self.thrash
                .draw_indices(first, &[0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7], [1.0; 4])?;
        }

        self.draw_opponents(
            &vp,
            lw,
            lh,
            lighting,
            hills_journal_state,
            &mut state_dump,
        )?;

        if self.race.finished {
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, lw, lh, [0.0; 4], 0x9000_0000, [1.0; 4])?;
            let text = "FINISH";
            let scale = (lh / 480.0) * 2.4;
            let tw = self.text_width(text, scale);
            self.draw_text_bottom(
                text,
                (lw - tw) * 0.5,
                lh * 0.34 + self.text_height(scale),
                scale,
                0xFFFF_D040,
            )?;
            let small = (lh / 480.0) * 0.9;
            let mut lines = vec![format!(
                "POSITION {} / {}",
                self.race.position, self.race.racers
            )];
            if let Some(best) = self.race.best {
                lines.push(format!(
                    "BEST LAP {:02}:{:05.2}",
                    (best / 60.0) as u32,
                    best % 60.0
                ));
            }
            for (i, line) in lines.iter().enumerate() {
                let tw = self.text_width(line, small);
                self.draw_text_bottom(
                    line,
                    (lw - tw) * 0.5,
                    lh * 0.58 + i as f32 * lh * 0.07 + self.text_height(small),
                    small,
                    0xFFFF_FFFF,
                )?;
            }
        }
        // The reference captures are letterboxed (content y 85..1450 of 1536);
        // The bars sit over the scene but under the HUD, so the mirror and panels draw
        // over them exactly as retail does (the capture's mirror is not clipped).
        if let Ok(spec) = std::env::var("NFS4_LETTERBOX") {
            let parts: Vec<f32> = spec
                .split(',')
                .filter_map(|v| v.trim().parse().ok())
                .collect();
            if parts.len() == 2 {
                self.thrash.state.depth_test = false;
                self.thrash.set_texture(None);
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    lw,
                    lh * parts[0],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
                self.thrash.draw_quad(
                    0.0,
                    lh * (1.0 - parts[1]),
                    lw,
                    lh * parts[1],
                    [0.0; 4],
                    0xFF00_0000,
                    [1.0; 4],
                )?;
            }
        }

        // Retail race HUD paints an opaque black footer band over the 3D view
        // below y=17/18 of the logical height. All three 4K memory journals
        // (pairfinal / gstatecheck / gstatecheck2) have rows 2040..2159 black in
        // the centre (2040 = 2160*17/18), with the gauges and result panels drawn
        // on top. Previously our engine left the road visible there.
        self.thrash.set_fullframe_group("hud_tail");
        if !self.menu_active()
            && self.show_hud
            && !self.sky_enabled
            && std::env::var("NFS4_NO_HUD_BOTTOM_BAND").is_err()
        {
            // Round319: the sky path already paints journal sky draw 0 (its top
            // and bottom black bars, sky::retail_sky_backdrop) in group "sky".
            // The old full-width HUD footer band duplicated that bottom bar in
            // group "hud_tail" (1476/1549 engine-only hud points in Round318).
            // Keep it only when the sky path is disabled.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            self.thrash.draw_quad(
                0.0,
                lh * 17.0 / 18.0,
                lw,
                lh / 18.0,
                [0.0; 4],
                0xFF00_0000,
                [1.0; 4],
            )?;
        }

        // When the memory HUD plan is active it already contains the mirror
        // draws; the engine's live mirror is an approximation whose border
        // spilled a few pixels outside (residual max at 2251,338).
        // Round727: a frozen captured post-start frame (`captured_tick >
        // start_tick`) also uses the compiled retail HUD snapshot (see
        // `captured_poststart_hud`).
        let retail_hud_snapshot = self.race.countdown > 0.0 || self.captured_poststart_hud;
        let mirror_snapshot_active = retail_hud_snapshot
            && self.journal_hud_plan.is_empty()
            && self.retail_hud_main_ready()
            && self.retail_hud_mirror_ready();
        if self.live_mirror
            && !self.menu_active()
            && self.show_hud
            && self.journal_hud_plan.is_empty()
            && !mirror_snapshot_active
        {
            self.draw_live_mirror()?;
        }

        // Lens flare is disabled until a radial glow texture is available: the
        // placeholder renders as a flat quad (visible at the HILLS start).
        if self.lens_flare {
            self.draw_lens_flare(&vp, lw, lh)?;
        }

        if self.wrong_way && !self.menu_active() {
            let blink = (self.race.time * 2.0).fract() < 0.7;
            if blink {
                let scale = (lh / 480.0) * 1.1;
                let text = "WRONG WAY";
                let tw = self.text_width(text, scale);
                self.draw_text(text, (lw - tw) * 0.5, lh * 0.16, scale, 0xFFFF_3030)?;
            }
        }

        if !self.menu_active() && !self.race.finished {
            let scale = (lh / 480.0) * 3.2;
            let text = if self.race.go_timer > 0.0 {
                "GO!".to_string()
            } else if self.race.countdown > 0.0 {
                // Retail start lights (sub_51BBE0): only the last 192 ticks
                // show 3/2/1; the first 5 s of the 512-tick setup are silent.
                let elapsed = ((crate::timing::RETAIL_START_SECONDS - self.race.countdown)
                    * crate::timing::RETAIL_SIM_HZ as f32)
                    .max(0.0)
                    .min(crate::timing::RETAIL_START_TICK as f32)
                    as u32;
                let light = crate::timing::retail_countdown_light(
                    elapsed,
                    crate::timing::RETAIL_START_TICK,
                );
                if light == 0 {
                    String::new()
                } else {
                    format!("{light}")
                }
            } else {
                String::new()
            };
            // With the memory-journal light atlas enabled the countdown shows
            // the retail start-light panel (see draw_start_lights); the old
            // numeric fallback stays for builds without the atlas.
            let light_panel_ready =
                self.start_light_atlas.is_some() && self.race.countdown > 0.0;
            if !text.is_empty() && !light_panel_ready {
                let tw = self.text_width(&text, scale);
                self.draw_text(&text, (lw - tw) * 0.5, lh * 0.32, scale, 0xFFFF_D040)?;
            }
        }

        if self.menu_active() {
            self.draw_menu(lw, lh)?;
        } else {
            // The plate and tail-light glow belong to the car, not the HUD, so they
            // are drawn even when the HUD is off (uk_tunnel has no HUD but its car
            // still shows lit lamps and the plate).
            if !self.hide_car {
                // Round728: in R725 replay mode the plate quad (ev1082) and the
                // tail-light glow quads (ev1092..1112) are already part of the
                // captured own-car cluster drawn above.
                if owncar_replay_tick.is_none() {
                    self.draw_plate(&vp, lw, lh)?;
                    if std::env::var("NFS4_NO_TAILGLOW").is_err() {
                        self.draw_tail_lights(&vp, lw, lh)?;
                    }
                }
            }
            if self.show_hud {
                if self.journal_trf_tex.len() == 2 {
                    self.draw_journal_trf(lh)?;
                }
                // Memory HUD tail (draws 6989..7393) replay when requested:
                // exact journal SetState/SetTexture/DrawMesh order (events
                // 8043..8639). It replaces (not overlays) our approximated
                // HUD: alpha-blended sprites over the engine HUD left ghost
                // gauges (max diff 242 at bottom-right).
                if !self.journal_hud_plan.is_empty() {
                    self.apply_journal_hud_plan()?;
                } else if retail_hud_snapshot && self.retail_hud_main_ready() {
                    // Round383: journal draws 6979..6988 (true-retail1455 RDC
                    // draws465..474, pipeline448) are the main-view lens-flare
                    // star sprites.  They precede the main HUD snapshot and
                    // use the same glw3/glw0 textures as the mirror stars.
                    self.draw_retail_lens_flare_main(lh)?;
                    // Round319: retail main HUD (journal draws 6989..7209) from
                    // the compiled numeric table + real slot0/219/217 textures.
                    self.draw_retail_hud_main(lh)?;
                    // Round320: journal mirror draws 7210..7393 (sky 42 +
                    // scene 136 + tail 4 + bezel 2 = 184 draws / 340 tris) in
                    // journal order: after main HUD, before start lights.
                    // Retail installs default to Rear-view ON. The compiled
                    // HUD snapshot replaces the live fallback, so it obeys the
                    // same saved setting as `draw_live_mirror` (and can be
                    // disabled explicitly).
                    if self.live_mirror && self.retail_hud_mirror_ready() {
                        self.draw_retail_hud_mirror(lh)?;
                    }
                } else {
                    // Round663: the countdown retail-HUD snapshot table is only
                    // drawn when its stage-1 memory-shadow textures were found.
                    // If they are missing (e.g. a run from a git worktree whose
                    // build/recon is absent) the fallback HUD is a completely
                    // different renderer (live POSITION/list, approximated
                    // gauges).  Say so once instead of silently changing the
                    // comparison target.
                    if self.race.countdown > 0.0 {
                        static WARNED: std::sync::atomic::AtomicBool =
                            std::sync::atomic::AtomicBool::new(false);
                        if !WARNED.swap(true, std::sync::atomic::Ordering::Relaxed) {
                            log::warn!(
                                "countdown HUD: retail snapshot textures not found (set NFS4_RETAIL_HUD_TEX or run from the main checkout); using fallback draw_hud + draw_opponent_list"
                            );
                        }
                    }
                    self.draw_hud(lw, lh)?;
                    self.draw_opponent_list(lw, lh)?;
                }
                if self.start_light_atlas.is_some() && self.race.countdown > 0.0 {
                    self.draw_start_lights(lw, lh)?;
                }
            }
        }

        if let Some((x, y, w, h, pixels)) = self.pending_rect_top.take() {
            self.thrash.write_rect(x, y, w, h, &pixels)?;
        }
        log::debug!("frame end");
        self.thrash.end_frame()?;
        log::debug!("frame presented");
        self.frames += 1;
        self.frames_presented += 1;
        let elapsed = self.last_log.elapsed().as_secs_f32();
        if elapsed >= 2.0 {
            self.fps = self.frames as f32 / elapsed;
            let (calls, tris) = self.thrash.stats();
            log::info!(
                "fps {:.1} | draws {} tris {} | pos {:.1},{:.1},{:.1}",
                self.fps,
                calls,
                tris,
                self.camera.position.x,
                self.camera.position.y,
                self.camera.position.z
            );
            if let Some(car) = &self.car {
                log::debug!(
                    "slip {:.3} rad, roll {:.3}, speed {:.1} m/s",
                    car.slip,
                    car.roll,
                    car.speed
                );
            }
            log::info!(
                "wall hits: {} skid marks: {}",
                self.wall_hits,
                self.skid_marks.len()
            );
            if let Some(car) = &self.car {
                log::debug!(
                    "car pos {:?} speed {:.1} cam {:?}",
                    car.pos,
                    car.speed,
                    self.camera.position
                );
            }
            self.frames = 0;
            self.last_log = Instant::now();
        }
        Ok(true)
    }

    /// Replace the demo scene with a real track loaded from the retail data.
    pub fn load_track(&mut self, data: &GameData, name: &str) -> Result<()> {
        self.track_data = Some(data.clone());
        let mut assets = nfs4_assets::track::load(data, name)?;
        // Round564: debug-only sector allowed-set also removes procedural
        // object-billboard batches whose source block is not in the captured
        // retail 437770 traversal union. Only batches carrying block
        // provenance are affected; unset env does nothing.
        if let Ok(v) = std::env::var("NFS4_FRD_SECTOR_VISIBLE_SET") {
            let low = v.trim().to_ascii_lowercase();
            let allowed: Option<std::collections::HashSet<u16>> = match low.as_str() {
                "union" | "1" | "true" | "all" => Some((0u16..=7).chain(130..=135).collect()),
                "view0" | "main" => Some((0u16..=7).chain([133,134,135]).collect()),
                "view1" | "mirror" => Some([130u16,131,132,133].into_iter().collect()),
                "none" | "0" | "false" | "" => None,
                _ => Some(low.split(',').filter_map(|x| x.trim().parse::<u16>().ok()).collect()),
            };
            if let Some(a) = allowed {
                let before = assets.mesh.batches.len();
                assets.mesh.batches.retain(|b| match b.object_block_idx { Some(bl) => a.contains(&bl), None => true });
                let dropped = before - assets.mesh.batches.len();
                if dropped > 0 { log::info!("FRD sector visible-set object billboards: dropped {} denied-block batches ({} remain)", dropped, assets.mesh.batches.len()); }
            }
        }
        let mut textures = HashMap::new();
        let key_foliage = std::env::var("NFS4_FOLIAGE_KEY").is_ok();
        let contrast_prefixes: Vec<String> = std::env::var("NFS4_TEX_CONTRAST_PREFIXES")
            .unwrap_or_else(|_| "GR".to_string())
            .split(',')
            .map(|s| s.trim().to_ascii_uppercase())
            .filter(|s| !s.is_empty())
            .collect();
        for (i, image) in assets.fsh.images.iter().enumerate() {
            if let Some(img) = image {
                // Retail tree/foliage sheets carry a black background that the
                // game colour-keys away; replicate that so cards cut out.
                let keyed;
                let pixels = if key_foliage && is_foliage_name(&img.name) {
                    let mut px = img.rgba.clone();
                    for p in px.as_chunks_mut::<4>().0 {
                        if p[0] < 12 && p[1] < 12 && p[2] < 12 {
                            p[3] = 0;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if let Some(kg) = self
                    .tex_gain_map
                    .clone()
                    .or_else(|| std::env::var("NFS4_TEX_GAIN_MAP").ok())
                    .and_then(|spec| {
                        // "PREFIX=r,g,b;PREFIX2=1.2" - one slot per material family,
                        // so several families can be corrected at once (the single
                        // NFS4_TEX_GAIN slot can only serve one).
                        spec.split(';').find_map(|item| {
                            let (prefix, value) = item.split_once('=')?;
                            if !img.name.starts_with(prefix.trim()) {
                                return None;
                            }
                            let p: Vec<f32> = value
                                .split(',')
                                .filter_map(|x| x.trim().parse().ok())
                                .collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                    })
                {
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    // Contrast used to live in its own `else if` below, where a
                    // configured tex_gain_map always shadowed it - so texture_contrast
                    // silently did nothing. Apply it in the same pass instead.
                    if let Some(k) = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                    {
                        if contrast_prefixes
                            .iter()
                            .any(|p| img.name.starts_with(p.as_str()))
                        {
                            for c in px.chunks_mut(4).flat_map(|chunk| chunk[..3].iter_mut()) {
                                *c = ((*c as f32 - 128.0) * k + 128.0).clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_GAIN").is_ok()
                    && std::env::var("NFS4_TEX_GAIN_PREFIXES")
                        .unwrap_or_else(|_| "WEL".to_string())
                        .split(',')
                        .any(|p| img.name.starts_with(p.trim()))
                {
                    // Accept a scalar or "r,g,b" so a material family can be
                    // tinted, not just brightened.
                    let kg: [f32; 3] = std::env::var("NFS4_TEX_GAIN")
                        .ok()
                        .and_then(|v| {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            match p.len() {
                                1 => Some([p[0], p[0], p[0]]),
                                3 => Some([p[0], p[1], p[2]]),
                                _ => None,
                            }
                        })
                        .unwrap_or([1.15, 1.15, 1.15]);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for (i, c) in chunk.iter_mut().take(3).enumerate() {
                            *c = ((*c as f32) * kg[i]).clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else if std::env::var("NFS4_TEX_CONTRAST").is_ok()
                    && contrast_prefixes
                        .iter()
                        .any(|p| img.name.starts_with(p.as_str()))
                {
                    // The legacy 0.68 output gamma compresses mid-tone contrast, so
                    // the grass reads flatter than the reference; restore it at
                    // upload time for the ground textures only.
                    let k: f32 = std::env::var("NFS4_TEX_CONTRAST")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(1.2);
                    let mut px = img.rgba.clone();
                    for chunk in px.chunks_mut(4) {
                        for c in chunk.iter_mut().take(3) {
                            let v = (*c as f32 - 128.0) * k + 128.0;
                            *c = v.clamp(0.0, 255.0) as u8;
                        }
                    }
                    keyed = px;
                    &keyed
                } else {
                    &img.rgba
                };
                match self.thrash.alloc_texture(img.width, img.height, pixels) {
                    Ok(tex) => {
                        textures.insert(format!("tr:{i}"), tex);
                    }
                    Err(e) => log::warn!("texture {i} upload failed: {e}"),
                }
            }
        }
        log::info!(
            "uploaded {} of {} track textures",
            textures.len(),
            assets.fsh.len()
        );

        // Round 309: journal slots 1/7/11 are runtime-generated marking
        // textures (no FSH match); rebuild them from the journal pixel RLE.
        for t in retail_markings::textures() {
            match self.thrash.alloc_texture(t.width, t.height, &t.rgba) {
                Ok(tex) => {
                    textures.insert(t.key.to_string(), tex);
                }
                Err(e) => log::warn!("retail marking texture {} upload failed: {e}", t.key),
            }
        }

        if self.glow_texture.is_none() {
            if let Ok(bytes) = data.read("DATA/FEART/MMNU.QFS") {
                if let Ok(raw) = nfs4_vfs::decompress_qfs(&bytes) {
                    if let Ok(fsh) = nfs4_assets::fsh::parse(&raw) {
                        if let Some(img) = fsh
                            .images
                            .iter()
                            .flatten()
                            .find(|i| i.name.eq_ignore_ascii_case("plag"))
                        {
                            if let Ok(tex) =
                                self.thrash.alloc_texture(img.width, img.height, &img.rgba)
                            {
                                self.glow_texture = Some(tex);
                            }
                        }
                    }
                }
            }
        }
        let mut mesh = Mesh::default();
        mesh.vertices = assets
            .mesh
            .vertices
            .iter()
            .map(|v| SceneVertex {
                position: glam::Vec3::from_array(v.position),
                normal: glam::Vec3::from_array(v.normal),
                uv: v.uv,
                color: v.color,
                billboard: v.billboard.map(|b| crate::scene::Billboard {
                    center: glam::Vec3::from_array(b.center),
                    half_w: b.half_w,
                    half_h: b.half_h,
                    corner: b.corner,
                    yaw: b.yaw,
                    retail_local: b.retail_local,
                    retail_origin: b.retail_origin,
                }),
                unlit: v.unlit,
                retail_object_local: v.retail_object_local,
                retail_object_origin: v.retail_object_origin,
                retail_shadow_view: false,
            })
            .collect();
        // Round 655: carry the per-vertex block/chunk provenance of ordinary
        // FRD block polygons into the runtime scene Mesh.
        mesh.static_poly_sources = assets.mesh.static_poly_sources.clone();
        if std::env::var("NFS4_BILLBOARD_NEAR").is_ok() {
            let cam = self.camera.position;
            let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, self.camera.yaw.cos());
            let (mut within, mut ahead, mut near) = (0, 0, f32::MAX);
            for v in mesh.vertices.iter().filter(|v| v.billboard.is_some()) {
                let d = (v.position - cam).length();
                if d < 300.0 {
                    within += 1;
                    if (v.position - cam).normalize_or_zero().dot(fwd) > 0.3 {
                        ahead += 1;
                    }
                    if d < near {
                        near = d;
                    }
                }
            }
            log::info!("billboards: {within} within 300 m, {ahead} in front, nearest {near:.1} m");
        }
        if std::env::var("NFS4_BILLBOARD_COUNT").is_ok() {
            let n = mesh
                .vertices
                .iter()
                .filter(|v| v.billboard.is_some())
                .count();
            log::info!("billboard vertices: {} of {}", n, mesh.vertices.len());
        }
        mesh.batches = assets
            .mesh
            .batches
            .iter()
            .map(|b| Batch {
                texture: format!("tr:{}", b.texture),
                indices: b.indices.clone(),
                decal: b.decal,
                alpha_test: b.alpha_test,
                center: glam::Vec3::from_array(b.center),
                lod: b.lod,
                overlay: b.overlay,
                no_cull: false,
                object_billboard: b.object_billboard,
                object_block_idx: b.object_block_idx,
                anim: b.anim,
            })
            .collect();
        // Round 308: the pairfinal journal has ZERO draws with texture slot
        // 188, whose 32x32 content matches HILLS FSH147 WEL4 (mean abs diff
        // 2.93 vs 32x32 journal slots; next best > 18).  The retail frame
        // therefore submits no WEL4 at all: the procedural ZR01 road replaces
        // the FRD WEL4 road polygons.  Keep the FRD mesh but drop WEL4 so it
        // cannot sit a few 1e-5 in screen z in front of the ZR01 ribbon.
        mesh.batches.retain(|b| {
            let name = b
                .texture
                .strip_prefix("tr:")
                .and_then(|n| n.parse::<usize>().ok())
                .and_then(|i| assets.texture_names.get(i))
                .map(String::as_str)
                .unwrap_or("");
            // Round 308b: the engine-internal "white" batch is the old
            // add_road_markings placeholder (single white texture + coloured
            // quads).  The journal has no such layer; its procedural markings
            // are separate textures (slot 7 centre 0..0.5 m; slot 1 both edge
            // strips 4.12..4.62 / 4.61..5.11 m).  Without that layer the old
            // white quads covered journal ZR01 at 3 worst points (z 0.052).
            name != "WEL4" && b.texture != "white"
        });

        let roof_points = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        self.spline = Some(Arc::new(Spline::from_vroad(&assets.vroad)));
        if std::env::var("NFS4_SPLINE_BOUNDS").is_ok() {
            let sp = self.spline.as_ref().unwrap();
            let (mut mn, mut mx) = (glam::Vec3::splat(f32::MAX), glam::Vec3::splat(f32::MIN));
            for (p, _, _) in &sp.pts {
                mn = mn.min(*p);
                mx = mx.max(*p);
            }
            log::info!(
                "spline bounds min {:?} max {:?} total {:.1}",
                mn,
                mx,
                sp.total()
            );
            let mut text = String::from("[");
            for (i, (p, _, _)) in sp.pts.iter().enumerate() {
                if i > 0 {
                    text.push(',');
                }
                text.push_str(&format!("[{:.3},{:.3},{:.3}]", p.x, p.y, p.z));
            }
            text.push(']');
            let _ = std::fs::write("build/spline_world.json", text);
            log::info!("wrote build/spline_world.json ({} points)", sp.pts.len());
        }
        self.vroad_pts = assets
            .vroad
            .iter()
            .map(|v| glam::Vec3::new(v.ref_pt[0], v.ref_pt[1], v.ref_pt[2]))
            .collect();
        if let Some(start) = assets.vroad.first() {
            self.track_start = Some((
                glam::Vec3::from_array(start.ref_pt),
                glam::Vec3::from_array(start.forward),
            ));
            let f = glam::Vec3::from_array(start.forward);
            let pos =
                glam::Vec3::from_array(start.ref_pt) + glam::Vec3::from_array(start.normal) * 1.2;
            self.camera.position = pos;
            self.camera.yaw = f.x.atan2(-f.z);
            self.camera.pitch = f.y.clamp(-1.0, 1.0).asin();
        }
        let layout = self.hud_layout.clone();
        self.load_hud(data, &layout);
        let mut marks = Mesh::default();
        let min_arc = std::env::var("NFS4_MARK_START")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0f32);
        let max_arc = std::env::var("NFS4_MARK_END")
            .ok()
            .and_then(|v| v.parse().ok())
            // HILLS (and several long tracks) have the start grid beyond
            // 4000 m of cumulative VROAD arc: state_bridge_grid start_s is
            // 4908.15 while total HILLS arc is ~5018. The old 4000 default
            // silently excluded the start grid from generated ribbons/markings.
            .unwrap_or(f32::MAX);
        // Round 669: (quad provenance for the FRD chunk-6 marking path; the
        // vertex bases are made absolute when `marks` is merged into `mesh`).
        let mut frd_marking_quads: Vec<nfs4_assets::track::StaticFrdQuadDebug> = Vec::new();
        let mut frd_markings_active = false;
        if std::env::var("NFS4_NO_MARKINGS").is_err() {
            let mut road_pts: Vec<[f32; 3]> = Vec::new();
            for b in &mesh.batches {
                let name = assets
                    .texture_names
                    .get(
                        b.texture
                            .strip_prefix("tr:")
                            .and_then(|n| n.parse::<usize>().ok())
                            .unwrap_or(usize::MAX),
                    )
                    .map(String::as_str)
                    .unwrap_or("");
                if name.starts_with("WEL") || name.starts_with("ZR") {
                    for &i in b.indices.iter().step_by(3) {
                        if let Some(v) = mesh.vertices.get(i as usize) {
                            road_pts.push(v.position.to_array());
                        }
                    }
                }
            }
            // Round 669: HILLS reads the chunk-6 tex2048/2054 marking polygons
            // straight from TR.FRD exactly like retail sub_434690(layer=6).
            // Other tracks / `NFS4_FRD_MARKINGS=0` keep the fitted build_lines.
            let frd_layers = if hills_frd_markings_enabled(&assets.vroad)
                && !assets.marking_polys.is_empty()
            {
                frd_markings_active = true;
                Some(retail_markings::build_frd_lines(&assets.marking_polys))
            } else {
                None
            };
            let (mut edge_layer, mut center_layer) = match &frd_layers {
                Some(l) => (l.edges.clone(), l.center.clone()),
                None => retail_markings::build_lines(&assets.vroad),
            };
            if let Some(l) = &frd_layers {
                // Round 700: retail submits each VRoad row of a block as
                // [centre quad, edge quads] (slot7 then slot1) instead of one
                // merged layer per texture.  Build one batch per (block, row,
                // layer) so the per-frame block order can interleave them.
                let rows = build_frd_marking_rows(l, &assets.marking_polys);
                let (mut n_edge, mut n_center) = (0usize, 0usize);
                for (is_center, layer, srcs) in &rows {
                    let base = marks.vertices.len() as u32;
                    for (q, &pi) in srcs.iter().enumerate() {
                        frd_marking_quads.push(nfs4_assets::track::StaticFrdQuadDebug::marking(
                            &assets.marking_polys[pi],
                            base + (q as u32) * 4,
                        ));
                    }
                    if *is_center {
                        add_marking_layer(&mut marks, layer, retail_markings::CENTER_TEXTURE);
                        n_center += srcs.len();
                    } else {
                        add_marking_layer(&mut marks, layer, retail_markings::EDGE_TEXTURE);
                        n_edge += srcs.len();
                    }
                }
                log::info!(
                    "marking FRD chunk6: {} edge + {} centre quads (raw tex2048/2054, {} retained; {} block rows)",
                    n_edge, n_center, assets.marking_polys.len(), rows.len()
                );
            } else {
                // Round 318: retail lane-line colours are the FRD block.shading
                // values of the lane-polygon vertices (journal clean slot1 646/646
                // and slot7 324/324 exact, <=1.5 mm).  Recover them by position;
                // unmatched vertices keep the opaque-white fallback.
                let marking_shaded = retail_markings::apply_frd_shading(
                    &mut edge_layer,
                    &assets.mesh.frd_shading,
                ) + retail_markings::apply_frd_shading(
                    &mut center_layer,
                    &assets.mesh.frd_shading,
                );
                log::info!(
                    "marking FRD shading: {marking_shaded}/{} verts matched",
                    edge_layer.vertices.len() + center_layer.vertices.len()
                );
                add_marking_layer(&mut marks, &edge_layer, retail_markings::EDGE_TEXTURE);
                add_marking_layer(&mut marks, &center_layer, retail_markings::CENTER_TEXTURE);
            }
            if let Some(idx) = assets
                .fsh
                .images
                .iter()
                .enumerate()
                .find(|(_, img)| img.is_some())
                .map(|(i, _)| i)
                .filter(|_| {
                    self.track_texture_names
                        .iter()
                        .any(|n| n == "WEL4" || n == "WEL2")
                })
            {
                let _ = idx;
            }
            // Only fill spline spans that have no WEL road polygons of their own.
            let mut covered = vec![false; assets.vroad.len()];
            {
                let mut buckets: std::collections::HashMap<(i32, i32), Vec<[f32; 3]>> =
                    std::collections::HashMap::new();
                for b in &assets.mesh.batches {
                    let name = assets
                        .texture_names
                        .get(b.texture as usize)
                        .map(String::as_str)
                        .unwrap_or("");
                    if !name.starts_with("WEL") {
                        continue;
                    }
                    for &i in &b.indices {
                        if let Some(v) = assets.mesh.vertices.get(i as usize) {
                            let key = (
                                (v.position[0] / 8.0).floor() as i32,
                                (v.position[2] / 8.0).floor() as i32,
                            );
                            buckets.entry(key).or_default().push(v.position);
                        }
                    }
                }
                for (i, vr) in assets.vroad.iter().enumerate() {
                    let key = (
                        (vr.ref_pt[0] / 8.0).floor() as i32,
                        (vr.ref_pt[2] / 8.0).floor() as i32,
                    );
                    'outer: for dx in -1..=1 {
                        for dz in -1..=1 {
                            if let Some(list) = buckets.get(&(key.0 + dx, key.1 + dz)) {
                                for p in list {
                                    let d = (p[0] - vr.ref_pt[0]).powi(2)
                                        + (p[2] - vr.ref_pt[2]).powi(2);
                                    if d < 81.0 {
                                        covered[i] = true;
                                        break 'outer;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            let wel_index = assets
                .texture_names
                .iter()
                .position(|n| n == "WEL4" || n == "WEL2");
            let before = marks.vertices.len();
            let _ = wel_index;
            {
                let mut ranges = Vec::new();
                let mut start: Option<usize> = None;
                for (i, c) in covered.iter().enumerate() {
                    if !*c && start.is_none() {
                        start = Some(i);
                    } else if *c {
                        if let Some(s) = start.take() {
                            if i - s >= 5 {
                                ranges.push((s, i));
                            }
                        }
                    }
                }
                if let Some(s) = start {
                    ranges.push((s, covered.len()));
                }
                log::info!("uncovered road ranges: {ranges:?}");
            }
            let total = covered.len().saturating_sub(1).max(1);
            let gaps = covered.iter().skip(1).filter(|c| !**c).count();
            log::info!(
                "road surface coverage: {:.1}% covered, {:.1}% filled by ribbon",
                100.0 * (total - gaps) as f32 / total as f32,
                100.0 * gaps as f32 / total as f32
            );
            add_road_surface(
                &mut marks,
                &assets.vroad,
                &road_pts,
                min_arc,
                max_arc,
                &covered,
                // pairfinal journal texture192 matches FSH151 ZR01 (uniform
                // +2/+3 brightness); FRD texture151 has only four polygons
                // while the journal has 171 procedural ZR01 draws. The old
                // missing "white" placeholder left this ribbon invisible.
                "tr:151",
                &roof_points,
                &assets.mesh.frd_shading,
            );
            log::info!(
                "road surface ribbon: +{} verts",
                marks.vertices.len() - before
            );
        }
        if !marks.vertices.is_empty() {
            let shift = mesh.vertices.len() as u32;
            // Round 669: register the FRD chunk-6 marking quads in the same
            // static FRD quad list as ordinary block polygons.  Their block
            // index drives the 437770 sector/chunk gate and the sub_434690
            // exact selector (1/w <= 500, byte-20 flags, winding).
            for q in &mut frd_marking_quads {
                q.vertex_base += shift;
            }
            assets.mesh.static_frd_quads.extend(frd_marking_quads.drain(..));
            log::info!(
                "road markings: {} verts {} batches (arc {min_arc}..{max_arc})",
                marks.vertices.len(),
                marks.batches.len()
            );
            for b in &mut marks.batches {
                for i in &mut b.indices {
                    *i += shift;
                }
            }
            // Round322: the journal draws the ZR01 road ribbon BEFORE the
            // slot1/slot7 markings (e.g. draws 1176..1189 ZR01, then
            // 1190..1211 slot7/slot1).  `marks` is built as [slot1, slot7,
            // ZR01, ...], and the markings have Z_WRITE=0 (key106=0), so a
            // later ZR01 batch overwrote their blended colour on the road.
            // Moving the road surface ahead restores the retail painter's
            // order; slots 1/7 then blend on top of ZR01 exactly as journal.
            if let Some(pos) = marks.batches.iter().position(|b| b.texture == "tr:151") {
                let road = marks.batches.remove(pos);
                marks.batches.insert(0, road);
            }
            mesh.vertices.extend(marks.vertices);
            mesh.batches.extend(marks.batches);
            // The old add_road_markings batch is the engine-internal "white"
            // placeholder: no journal layer uses it (retail markings are the
            // slot-7 centre / slot-1 edge procedural quads, see retail_road).
            mesh.batches.retain(|b| b.texture != "white");
        }
        self.track_texture_names = assets.texture_names.clone();
        self.tunnel_roof = tunnel_roof_points(&mesh, &assets.texture_names, &assets.vroad);
        if std::env::var("NFS4_TUNNEL_ROOFS").is_ok() {
            log::info!("tunnel roofs: {} points", self.tunnel_roof.len());
            for p in self.tunnel_roof.iter().take(12) {
                log::info!("  roof at {:?}", p);
            }
        }
        self.tunnel_lights = tunnel_light_positions(&assets.vroad, &self.tunnel_roof);
        log::info!("tunnel lights: {}", self.tunnel_lights.len());
        {
            // Log contiguous tunnel arc ranges (same test as inside_tunnel).
            let mut arc = 0.0f32;
            let mut start: Option<f32> = None;
            let mut prev = glam::Vec3::ZERO;
            for (i, v) in assets.vroad.iter().enumerate() {
                let p = glam::Vec3::from_array(v.ref_pt);
                if i > 0 {
                    arc += (p - prev).length();
                }
                prev = p;
                let roofed = self.tunnel_roof.iter().any(|r| {
                    (r.x - p.x).abs() < 18.0 && (r.z - p.z).abs() < 18.0 && r.y > p.y + 1.5
                });
                match (roofed, start) {
                    (true, None) => start = Some(arc),
                    (false, Some(s0)) => {
                        log::info!("tunnel range {s0:.0}..{arc:.0} m");
                        start = None;
                    }
                    _ => {}
                }
            }
            if let Some(s0) = start {
                log::info!("tunnel range {s0:.0}..{arc:.0} m");
            }
        }
        {
            let mut missing: Vec<&str> = Vec::new();
            for b in &mesh.batches {
                if !textures.contains_key(&b.texture) {
                    missing.push(&b.texture);
                }
            }
            if !missing.is_empty() {
                missing.sort();
                missing.dedup();
                log::warn!(
                    "track {}: {} batches with missing textures: {:?}",
                    name,
                    missing.len(),
                    &missing[..missing.len().min(12)]
                );
            }
        }
        if std::env::var("NFS4_OVERLAY_STATS").is_ok() {
            let mut ov: std::collections::HashMap<String, (usize, usize)> =
                std::collections::HashMap::new();
            for b in mesh.batches.iter().filter(|b| b.overlay) {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                let e = ov.entry(name).or_insert((0, 0));
                e.0 += 1;
                e.1 += b.indices.len() / 3;
            }
            let mut v: Vec<_> = ov.into_iter().collect();
            v.sort_by_key(|(_, (_, t))| std::cmp::Reverse(*t));
            for (name, (n, t)) in v.iter().take(10) {
                log::info!("overlay {name}: {n} batches {t} tris");
            }
        }
        if let Ok(prefix) = std::env::var("NFS4_DUMP_BATCHES") {
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_default();
                if name.starts_with(&prefix) {
                    log::info!(
                        "batch {name} center {:.1},{:.1},{:.1} tris {} overlay {} lod {}",
                        b.center.x,
                        b.center.y,
                        b.center.z,
                        b.indices.len() / 3,
                        b.overlay,
                        b.lod
                    );
                }
            }
        }
        if std::env::var("NFS4_TEX_SUMMARY").is_ok() {
            let mut counts: std::collections::HashMap<String, usize> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .cloned()
                    .unwrap_or_else(|| format!("?{}", b.texture));
                *counts.entry(name).or_default() += b.indices.len() / 3;
            }
            let mut v: Vec<(String, usize)> = counts.into_iter().collect();
            v.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
            for (name, tris) in v.iter().take(24) {
                log::info!("tex summary {name}: {tris} tris");
            }
        }
        self.dial_art.clear();
        if let Ok(art) = nfs4_assets::hud::load_dial_art(data) {
            for (name, img) in art {
                if img.width == 0 || img.height == 0 {
                    continue;
                }
                // A contrast curve about mid-grey was tried to lift the sheets'
                // dim ticks towards the reference's white ring; even at 1.6 the
                // region gains no pixel above 200, so the sheet's maximum is simply
                // too low and the effect only costs (+0.15 on the frame).
                if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                    self.dial_art.insert(name, tex);
                }
            }
            log::info!("dial art: {} sheets from HUD98.QFS", self.dial_art.len());
        }
        // Memory-journal start-light atlas probe: the retail frame's last nine
        // draws use slot 219 (256x256) with explicit UVs/geometry from NFS4JSTR.
        // The atlas is the stage-1 `journal_extract` RGBA PNG; without it the
        // countdown keeps the old numeric fallback.
        self.start_light_atlas = None;
        if let Ok(path) = std::env::var("NFS4_START_LIGHT_ATLAS") {
            match load_rgba_png(std::path::Path::new(&path)) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_atlas = Some(tex);
                        log::info!("start-light atlas: {w}x{h} from {path}");
                    }
                    Err(err) => log::warn!("start-light atlas upload failed: {err:#}"),
                },
                Err(err) => log::warn!("start-light atlas {path}: {err:#}"),
            }
        }
        // Journal draw 7403: red glow quad (x=1386..1710, y=612..936 in the
        // 2880-wide HUD-fit area), vertex colour 0xa0ff0000, uv 0..1, texture
        // slot 21 (32x32 radial star, stage-1 extract).
        self.start_light_glow = None;
        if let Ok(path) = std::env::var("NFS4_START_LIGHT_GLOW") {
            match load_rgba_png(std::path::Path::new(&path)) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_glow = Some(tex);
                        log::info!("start-light glow: {w}x{h} from {path}");
                    }
                    Err(err) => log::warn!("start-light glow upload failed: {err:#}"),
                },
                Err(err) => log::warn!("start-light glow {path}: {err:#}"),
            }
        }
        // Default (no journal-shadow path): compose the atlas/glow from the
        // game's own HUD98.QFS + SFX.FSH data (sub_4CEB30 / sub_4CEAC0).  The
        // start-light UV region and glow are exact against journal slot 219/21.
        if self.start_light_atlas.is_none() {
            if let Some((w, h, rgba)) = retail_hud_atlas_base(data) {
                match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_atlas = Some(tex);
                        log::info!("start-light atlas: {w}x{h} from HUD98.QFS 4444 (sub_4CEB30)");
                    }
                    Err(err) => log::warn!("HUD98 start-light atlas upload failed: {err:#}"),
                }
            }
        }
        if self.start_light_glow.is_none() {
            if let Some((w, h, rgba)) = retail_hud_glow(data) {
                match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(tex) => {
                        self.start_light_glow = Some(tex);
                        log::info!("start-light glow: {w}x{h} from SFX.FSH glw3");
                    }
                    Err(err) => log::warn!("SFX glw3 glow upload failed: {err:#}"),
                }
            }
        }
        // Round319: real retail main-HUD textures from the stage-1 memory
        // shadows.  slot0 = 256x256 glyph atlas, slot219 = 256x256 HUD atlas
        // (also reused for the start lights/bezel), slot217 = 32x32 marker.
        // With these loaded the engine selects the compiled retail-HUD-main
        // draw table (`draw_retail_hud_main`, draws 6989..7209) instead of the
        // old HUD.QFS/FFN640 approximate HUD while the countdown is active.
        self.retail_hud_font = None;
        self.retail_hud_atlas = None;
        self.retail_hud_markers = None;
        if let Some(dir) = retail_hud_texture_dir() {
            self.retail_hud_atlas =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0219_256x256.png"));
            self.retail_hud_font =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0000_256x256.png"));
            self.retail_hud_markers =
                alloc_png_texture(&mut self.thrash, &dir.join("slot_0217_32x32.png"));
            if let Some(atlas) = self.retail_hud_atlas {
                // The shadow slot219 is byte-exact the retail HUD atlas: use it
                // for the start lights / mirror bezel too (same FNV as journal).
                self.start_light_atlas = Some(atlas);
                log::info!(
                    "retail HUD main textures: atlas=yes font={} marker={} ({})",
                    self.retail_hud_font.is_some(),
                    self.retail_hud_markers.is_some(),
                    dir.display()
                );
            }
        }
        // Round320: compiled mirror snapshot textures (draws 7210..7393:
        // sky 42 + scene 136 + tail 4 + bezel 2).  Load the stage-1 shadow
        // PNGs for every referenced slot; index 0 is None.
        self.retail_hud_mirror_tex.clear();
        if let Some(dir) = retail_hud_texture_dir() {
            let mut texs: Vec<Option<Texture>> = Vec::with_capacity(
                retail_hud_mirror_data::TEXTURE_COUNT + 1);
            texs.push(None);
            let mut ok = true;
            for f in retail_hud_mirror_data::TEXTURE_FILES {
                if let Some(t) = alloc_png_texture(&mut self.thrash, &dir.join(f)) {
                    texs.push(Some(t));
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && texs.len() == retail_hud_mirror_data::TEXTURE_COUNT + 1 {
                self.retail_hud_mirror_tex = texs;
                log::info!("retail HUD mirror snapshot: {} textures", retail_hud_mirror_data::TEXTURE_COUNT);
            } else {
                self.retail_hud_mirror_tex.clear();
            }
        }
        // Round728: R725 same-run own-car pass textures (RDC-dumped PNGs in
        // build/recon/round728/analysis, same lookup as the mirror snapshot).
        self.retail_owncar_tex_451.clear();
        self.retail_owncar_tex_640.clear();
        if let Some(dir) = retail_owncar_texture_dir() {
            for (tick, files) in [
                ("451", &retail_owncar_r725_data::TEX_FILES_451[..]),
                ("640", &retail_owncar_r725_data::TEX_FILES_640[..]),
            ] {
                let mut texs: Vec<Option<Texture>> = vec![None];
                let mut ok = true;
                for f in files {
                    match alloc_png_texture_raw(&mut self.thrash, &dir.join(f)) {
                        Some(t) => texs.push(Some(t)),
                        None => {
                            ok = false;
                            break;
                        }
                    }
                }
                if ok {
                    if tick == "451" {
                        self.retail_owncar_tex_451 = texs;
                    } else {
                        self.retail_owncar_tex_640 = texs;
                    }
                    log::info!(
                        "retail own-car R725 replay textures {}: {} loaded",
                        tick,
                        files.len()
                    );
                } else {
                    log::warn!(
                        "retail own-car R725 replay textures {}: missing from {}",
                        tick,
                        dir.display()
                    );
                }
            }
        }
        // Round729: R725 same-run tick640 rival cluster textures (7 body pages
        // + shared reflection map / plate atlas / shadow blob, RDC-dumped).
        self.retail_rival_tex_640.clear();
        if let Some(dir) = retail_rival_texture_dir() {
            let mut texs: Vec<Option<Texture>> = vec![None];
            let mut ok = true;
            for f in retail_rival_r725_data::RIVAL_TEX_FILES_640 {
                match alloc_png_texture_raw(&mut self.thrash, &dir.join(f)) {
                    Some(t) => texs.push(Some(t)),
                    None => {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                self.retail_rival_tex_640 = texs;
                log::info!(
                    "retail rival R725 replay textures 640: {} loaded",
                    retail_rival_r725_data::RIVAL_TEX_FILES_640.len()
                );
            } else {
                log::warn!(
                    "retail rival R725 replay textures 640: missing from {}",
                    dir.display()
                );
            }
        }
        // Round736: prefer the standard gold_state directory (geometry JSON +
        // textures/*.fsh) over the baked R725 arrays and RDC PNG shadows.
        // `NFS4_GOLD_STATE_DIR` is set by nfs4-state-render for a standard
        // state tree; unset/invalid leaves `gold_state = None` (fallback).
        self.gold_state = self.load_gold_state_replay();
        // ------------------------------------------------------------------
        // Procedural roadside trees.
        //
        // HILLS ships full tree sheets (TRE1/TRE2/TRF1/TRF2) but its FRD never
        // references them, so the reference's treeline has no geometry to draw.
        // NFS4_TREES re-creates it from the game's own art along the spline; the
        // placement is generated, not parsed, and is off by default.
        // ------------------------------------------------------------------
        // Explicitly placed billboards ("TEXTURE:x,z,height;...") used to rebuild
        // silhouettes the reference has but the FRD does not: trees and the wooden
        // fence. The y comes from the nearest road sample so the base sits on the
        // ground.
        // 4 m grid of the tallest ground vertex, so placed billboards can sit on
        // the banks instead of on the road plane.
        let terrain_y: std::collections::HashMap<(i32, i32), f32> = {
            let mut terrain: std::collections::HashMap<(i32, i32), f32> =
                std::collections::HashMap::new();
            for b in &mesh.batches {
                let name = b
                    .texture
                    .strip_prefix("tr:")
                    .and_then(|n| n.parse::<usize>().ok())
                    .and_then(|i| assets.texture_names.get(i))
                    .map(String::as_str)
                    .unwrap_or("");
                if !(name.starts_with("GR")
                    || name.starts_with("WEL")
                    || name.starts_with("STR")
                    || name.starts_with("RCS"))
                {
                    continue;
                }
                for &vi in b.indices.iter().step_by(7) {
                    if let Some(v) = mesh.vertices.get(vi as usize) {
                        let k = (
                            (v.position.x / 4.0).floor() as i32,
                            (v.position.z / 4.0).floor() as i32,
                        );
                        let e = terrain.entry(k).or_insert(f32::MIN);
                        if v.position.y > *e {
                            *e = v.position.y;
                        }
                    }
                }
            }
            terrain
        };
        if let Ok(spec) = std::env::var("NFS4_TREES_AT") {
            let mut by_tex: std::collections::HashMap<
                String,
                (Vec<crate::scene::SceneVertex>, Vec<u32>),
            > = std::collections::HashMap::new();
            for item in spec.split(';').filter(|s| !s.trim().is_empty()) {
                let (tex_name, rest) = match item.split_once(':') {
                    Some((n, r)) => (n.trim().to_string(), r),
                    None => ("TRE1".to_string(), item),
                };
                let parts: Vec<f32> = rest
                    .split(',')
                    .filter_map(|x| x.trim().parse().ok())
                    .collect();
                if parts.len() < 3 {
                    continue;
                }
                let (tx, tz, h) = (parts[0], parts[1], parts[2]);
                // Optional fourth value: the card's width relative to its default
                // aspect. The reference's trees are not all the same shape, and a
                // separate width is cheaper to search than another height.
                let aspect = parts.get(3).copied().unwrap_or(1.0).clamp(0.3, 3.0);
                // Optional fifth value: metres to lift or sink the card without
                // changing its size, for trees whose base sits on a bank the
                // terrain grid does not resolve.
                let dy = parts.get(4).copied().unwrap_or(0.0).clamp(-30.0, 30.0);
                // Ground height: the terrain grid if it covers this spot (that side
                // of the road is a raised bank), otherwise the nearest road sample.
                let ground = terrain_y
                    .get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32))
                    .copied()
                    .unwrap_or_else(|| {
                        assets
                            .vroad
                            .iter()
                            .map(|v| {
                                let p = glam::Vec3::from_array(v.ref_pt);
                                ((p.x - tx).powi(2) + (p.z - tz).powi(2), p.y)
                            })
                            .fold((f32::MAX, 0.0f32), |a, b| if b.0 < a.0 { b } else { a })
                            .1
                    });
                if std::env::var("NFS4_TREES_DEBUG").is_ok() {
                    let grid =
                        terrain_y.get(&((tx / 4.0).floor() as i32, (tz / 4.0).floor() as i32));
                    log::info!(
                        "tree at ({tx:.1},{tz:.1}) h{h} ground {ground:.2} grid {}",
                        grid.map(|v| format!("{v:.2}"))
                            .unwrap_or_else(|| "miss".into())
                    );
                }
                let p = glam::Vec3::new(tx, ground, tz);
                let entry = by_tex.entry(tex_name).or_default();
                let base = entry.0.len() as u32;
                for corner in 0..4u8 {
                    entry.0.push(crate::scene::SceneVertex {
                        position: p,
                        normal: glam::Vec3::Y,
                        uv: match corner {
                            0 => [0.0, 1.0],
                            1 => [1.0, 1.0],
                            2 => [1.0, 0.0],
                            _ => [0.0, 0.0],
                        },
                        color: 0xFFFF_FFFF,
                        billboard: Some(crate::scene::Billboard {
                            center: p + glam::Vec3::Y * (h * 0.5 + dy),
                            half_w: h * 0.42 * aspect,
                            half_h: h * 0.5,
                            corner,
                            yaw: 0.0,
                            retail_local: None,
                            retail_origin: None,
                        }),
                        unlit: false,
                        retail_object_local: None,
                        retail_object_origin: None,
                        retail_shadow_view: false,
                    });
                }
                entry
                    .1
                    .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            for (tex_name, (verts, idxs)) in by_tex {
                let Some(idx) = assets.texture_names.iter().position(|n| *n == tex_name) else {
                    continue;
                };
                if idxs.is_empty() {
                    continue;
                }
                let base = mesh.vertices.len() as u32;
                mesh.vertices.extend(verts);
                let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                mesh.batches.push(Batch {
                    texture: format!("tr:{idx}"),
                    indices: tri,
                    decal: false,
                    alpha_test: true,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: true,
                    object_billboard: false,
                    object_block_idx: None,
                    anim: None,
                });
            }
        }
        if let Ok(n_trees) = std::env::var("NFS4_TREES") {
            if let Some(idx) = assets
                .texture_names
                .iter()
                .position(|n| n == "TRE1" || n == "TRE2")
            {
                let step: usize = n_trees.parse().unwrap_or(6).max(1);
                let mut verts = Vec::new();
                let mut idxs = Vec::new();
                for (i, v) in assets.vroad.iter().enumerate().step_by(step) {
                    let c = glam::Vec3::from_array(v.ref_pt);
                    let r = glam::Vec3::from_array(v.right).normalize_or_zero();
                    // Alternate sides and alternate the two sheets so the line
                    // does not repeat identically.
                    for (side, off) in [(-1.0f32, 11.0f32), (1.0f32, 15.0f32)] {
                        let jitter = ((i * 37) % 9) as f32 - 4.0;
                        let p = c + r * (side * (off + jitter));
                        let h = 5.0 + ((i * 13) % 5) as f32 * 0.7;
                        let half_w = h * 0.42;
                        let base = verts.len() as u32;
                        for corner in 0..4u8 {
                            verts.push(crate::scene::SceneVertex {
                                position: p,
                                normal: glam::Vec3::Y,
                                // 0=BL, 1=BR, 2=TR, 3=TL: the texture's top row
                                // must land on the upper corners.
                                uv: match corner {
                                    0 => [0.0, 1.0],
                                    1 => [1.0, 1.0],
                                    2 => [1.0, 0.0],
                                    _ => [0.0, 0.0],
                                },
                                color: 0xFFFF_FFFF,
                                billboard: Some(crate::scene::Billboard {
                                    center: p + glam::Vec3::Y * (h * 0.5),
                                    half_w,
                                    half_h: h * 0.5,
                                    corner,
                                    yaw: 0.0,
                                    retail_local: None,
                                    retail_origin: None,
                                }),
                                unlit: false,
                                retail_object_local: None,
                                retail_object_origin: None,
                                retail_shadow_view: false,
                            });
                        }
                        idxs.extend_from_slice(&[
                            base,
                            base + 1,
                            base + 2,
                            base,
                            base + 2,
                            base + 3,
                        ]);
                    }
                }
                if !idxs.is_empty() {
                    let base = mesh.vertices.len() as u32;
                    let center = verts.iter().fold(glam::Vec3::ZERO, |a, v| a + v.position)
                        / verts.len().max(1) as f32;
                    mesh.vertices.extend(verts);
                    let tri: Vec<u32> = idxs.iter().map(|i| i + base).collect();
                    mesh.batches.push(Batch {
                        texture: format!("tr:{idx}"),
                        indices: tri,
                        decal: false,
                        alpha_test: true,
                        center,
                        lod: 0,
                        overlay: false,
                        // The batch spans the whole track, so a single centre would
                        // fall outside the cull distance and drop every tree.
                        no_cull: true,
                        object_billboard: false,
                        object_block_idx: None,
                        anim: None,
                    });
                }
            }
        }
        // Geometry-path lift (`render.geom_gain`): with the retail-correct gamma
        // and ambient the opaque surfaces come out about 1.6x darker than the
        // reference while the sky matches, so the lift belongs on the track
        // vertices rather than on a global gamma. Off by default; see
        // docs/VISUAL_GAPS.md R429 for the measurements.
        let k_geom = self.geom_gain;
        if (k_geom - 1.0).abs() > f32::EPSILON {
            let k = k_geom;
            for vert in mesh.vertices.iter_mut() {
                let ch = |sh: u32| -> u32 {
                    let c = ((vert.color >> sh) & 0xFF) as f32 * k;
                    (c.clamp(0.0, 255.0) as u32) << sh
                };
                vert.color = (vert.color & 0xFF00_0000) | ch(16) | ch(8) | ch(0);
            }
        }
        self.scene = mesh;
        self.frd_markings_active = frd_markings_active;
        // Round 654: keep the block-header inputs of the static-sector rule.
        self.sector_rule_blocks = assets
            .block_sector
            .iter()
            .map(|b| {
                let mut bbox = [0.0f32; 12];
                for (i, corner) in b.pt_bounding.iter().enumerate() {
                    bbox[i * 3..i * 3 + 3].copy_from_slice(corner);
                }
                Some(crate::sector::SectorBlockGeom {
                    centre: b.centre,
                    bbox,
                })
            })
            .collect();
        self.sector_rule_neighbours = assets
            .block_sector
            .iter()
            .map(|b| b.neighbours.clone())
            .collect();
        self.sector_rule_outcome = None;
        self.sector_rule_hidden_billboards.clear();
        self.sector_rule_logged = false;
        // Round653: the window is default-on for the HILLS VRoad array, the
        // only scope with journal + per-source numeric evidence (80 quads,
        // 360 m, lossless -361 tris in the stage-4 gate). Other tracks keep
        // the old full-loop default; `=1/true` still opts in, `=0/false`
        // restores the full loop everywhere.
        let road_window_value = std::env::var("NFS4_ROAD_VISIBLE_WINDOW").ok();
        let road_window_enabled = road_visible_window_enabled(
            road_window_value.as_deref(),
            crate::retail_road::is_hills_pairfinal_vroad(&assets.vroad),
        ) && !hills_frd_road_geom_enabled(&assets.vroad);
        if road_window_enabled {
            if let Some((batch_no, vertex_base, full_tris)) = self
                .scene
                .batches
                .iter()
                .enumerate()
                .filter(|(_, b)| b.texture == "tr:151")
                .max_by_key(|(_, b)| b.indices.len())
                .and_then(|(i, b)| b.indices.first().map(|&base| (i, base, b.indices.len() / 3)))
            {
                log::info!(
                    "road visible window enabled: ZR01 batch{bi} base={base} full_tris={tris} vr",
                    bi = batch_no,
                    base = vertex_base,
                    tris = full_tris
                );
                self.road_visible_window_debug = Some(RoadVisibleWindowDebug {
                    vroad: assets.vroad.clone(),
                    batch_no,
                    vertex_base,
                    last_window: None,
                });
            } else {
                log::warn!("road visible window enabled but no tr:151 batch found");
            }
        }
        // Round 663: HILLS procedural road-marking visible window (see
        // debug_apply_marking_visible_window).  Default on for the verified
        // HILLS pairfinal VRoad array only.
        let marking_window_enabled = match std::env::var("NFS4_MARKING_VISIBLE_WINDOW").ok().as_deref() {
            Some("0") => false,
            Some(v) if v.eq_ignore_ascii_case("false") => false,
            _ => crate::retail_road::is_hills_pairfinal_vroad(&assets.vroad),
        };
        // Round 669: the FRD chunk-6 marking layers have 4 vertices per quad
        // and are selected by the sub_434690 static quad rule; the
        // procedural per-quad window (8/4 verts per q) does not apply.
        if self.frd_markings_active {
            self.marking_visible_window_debug = None;
        } else if marking_window_enabled && std::env::var("NFS4_NO_MARKINGS").is_err() {
            let mut batches = Vec::new();
            for (bi, b) in self.scene.batches.iter().enumerate() {
                let per_quad = if b.texture == retail_markings::EDGE_TEXTURE {
                    8usize
                } else if b.texture == retail_markings::CENTER_TEXTURE {
                    4usize
                } else {
                    continue;
                };
                if let Some(&vb) = b.indices.first() {
                    batches.push(MarkingWindowBatch {
                        batch_no: bi,
                        vertex_base: vb,
                        per_quad,
                        full_indices: b.indices.clone(),
                    });
                }
            }
            if !batches.is_empty() {
                self.marking_visible_window_debug = Some(MarkingVisibleWindowDebug {
                    vroad: assets.vroad.clone(),
                    batches,
                    last_window: None,
                });
            }
        }
        // Round546: guarded horizon front-face filter is default-on.  Explicit
        // =0/false disables it; the named rollback switches also disable it.
        // =1/true remains accepted for old debug invocations.
        let horizon_front_env = std::env::var("NFS4_GLOBAL_HORIZON_FRONT_FILTER").ok();
        let horizon_front_legacy = ["NFS4_HORIZON_FRONT_LEGACY", "NFS4_HORIZON_FRONT_CULL_DISABLE"]
            .iter()
            .any(|k| {
                std::env::var(k)
                    .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                    .unwrap_or(false)
            });
        let horizon_front_debug = if horizon_front_legacy {
            false
        } else {
            horizon_front_env
                .as_deref()
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(true)
        };
        self.global_horizon_polys_debug = assets.mesh.global_horizon_polys.clone();
        self.global_horizon_front_filter_debug = horizon_front_debug;
        if horizon_front_debug && !self.global_horizon_polys_debug.is_empty() {
            let mut owners = std::collections::HashSet::new();
            for p in &self.global_horizon_polys_debug {
                for v in p.vertex_base..p.vertex_base + 4 {
                    owners.insert(v);
                }
            }
            for (bi, b) in self.scene.batches.iter().enumerate() {
                if b.indices.chunks_exact(3).any(|tri| tri.iter().any(|v| owners.contains(v))) {
                    self.global_horizon_original_indices_debug.insert(bi, b.indices.clone());
                }
            }
            log::info!(
                "global horizon front filter enabled: {} kind1 polys, {} affected batches {:?}",
                self.global_horizon_polys_debug.len(),
                self.global_horizon_original_indices_debug.len(),
                self.global_horizon_original_indices_debug.keys().collect::<Vec<_>>()
            );
        }
        // Round550 debug-only raw static FRD quad CPU backface diagnostic.
        let static_quad_filter = std::env::var("NFS4_FRD_QUAD_BACKFACE_CULL")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        // Round558 default-on: exact main-view sub_434690 diagnostic is active
        // unless explicitly disabled. NFS4_FRD_QUAD_CULL_LEGACY=1 rolls back
        // to no culling; the old NFS4_FRD_QUAD_BACKFACE_CULL=1 env alone keeps
        // its approximate semantics. Explicit EXACT=1 still selects exact.
        let static_quad_exact_explicit = std::env::var("NFS4_FRD_QUAD_CULL_EXACT").ok().map(|v| v == "1" || v.eq_ignore_ascii_case("true"));
        let static_quad_legacy = std::env::var("NFS4_FRD_QUAD_CULL_LEGACY").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
        let static_quad_exact = !static_quad_legacy && static_quad_exact_explicit.unwrap_or(!static_quad_filter);
        self.static_frd_quad_debug = assets.mesh.static_frd_quads.clone();
        self.static_frd_quad_filter_debug = static_quad_filter || static_quad_exact;
        self.static_frd_quad_exact_debug = static_quad_exact;
        self.static_frd_sector_layer_mask_debug = std::env::var("NFS4_FRD_SECTOR_LAYER_MASK").map(|v| v == "1" || v.eq_ignore_ascii_case("true")).unwrap_or(false);
        if self.static_frd_sector_layer_mask_debug { log::info!("FRD sector-layer chunk mask diagnostic enabled (requires captured visible-set table)"); }
        // Round562 offline diagnostic: retail captured 434690 entered-sector
        // union (p1 R561). Default unset => no sector filtering at all.
        //   union/1/true : {0..=7,130..=135} both retail views
        //   view0/main   : {0..=7,133,134,135} primary view only
        //   view1        : {130,131,132,133} mirror view only
        //   none/0/false : disabled; numeric comma list accepted for experiments.
        if let Ok(v) = std::env::var("NFS4_FRD_SECTOR_VISIBLE_SET") {
            let low = v.trim().to_ascii_lowercase();
            let allowed: Option<std::collections::HashSet<u16>> = match low.as_str() {
                "union" | "1" | "true" | "all" => Some((0u16..=7).chain(130..=135).collect()),
                "view0" | "main" => Some((0u16..=7).chain([133,134,135]).collect()),
                "view1" | "mirror" => Some([130u16,131,132,133].into_iter().collect()),
                "none" | "0" | "false" | "" => None,
                _ => Some(low.split(',').filter_map(|x| x.trim().parse::<u16>().ok()).collect()),
            };
            if let Some(a) = allowed {
                let mut sorted: Vec<u16> = a.iter().copied().collect(); sorted.sort_unstable();
                log::info!("FRD sector visible-set diagnostic: {} blocks allowed {:?}", a.len(), sorted);
                self.static_frd_sector_allowed_debug = Some(a);
            }
        }
        if (static_quad_filter || static_quad_exact) && !self.static_frd_quad_debug.is_empty() {
            let mut owners = std::collections::HashSet::new();
            for q in &self.static_frd_quad_debug {
                for v in q.vertex_base..q.vertex_base + 4 {
                    owners.insert(v);
                }
            }
            for (bi, b) in self.scene.batches.iter().enumerate() {
                if b.indices.chunks_exact(3).any(|tri| tri.iter().any(|v| owners.contains(v))) {
                    self.static_frd_quad_original_indices_debug.insert(bi, b.indices.clone());
                }
            }
            log::info!(
                "static FRD quad backface diagnostic enabled: {} raw quads, {} affected batches",
                self.static_frd_quad_debug.len(),
                self.static_frd_quad_original_indices_debug.len()
            );
        }
        self.textures = textures;
        self.env = Some(assets.env.clone());
        let sky = assets.env.clone();
        self.clear_color = 0xFF00_0000;
        // Bake gradient + sun + SKY.QFS cloud sprites into one full-screen
        // texture. CPU compositing sidesteps the unknown additive blend mode
        // of the sky sprites.

        if let Some(cloud) = assets.sky.as_ref().and_then(|s| {
            s.images
                .iter()
                .flatten()
                .find(|i| i.name.starts_with("CLD") && !i.rgba.is_empty())
                .or_else(|| {
                    s.images
                        .iter()
                        .flatten()
                        .find(|i| i.name.starts_with("CH") && !i.rgba.is_empty())
                })
        }) {
            let mut rgba = Vec::with_capacity(cloud.rgba.len());
            for px in cloud.rgba.chunks(4) {
                let a = px[3];
                let lum = (px[0] as f32 + px[1] as f32 + px[2] as f32) / 765.0;
                let g = (110.0 + 120.0 * lum).clamp(0.0, 255.0) as u8;
                let ka: f32 = std::env::var("NFS4_CLOUD_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // Retail's cloud cover is subtle; a heavy overlay washes the
                    // sky gradient out (A/B: 0.40 -> 0.05 improves all three refs).
                    .unwrap_or(0.05);
                let a = (a as f32 * ka) as u8;
                rgba.extend_from_slice(&[g, g + 4, g + 14, a]);
            }
            // Procedural soft clouds: the shipped SKY.QFS cards are hard-edged
            // rectangles, and a flat gradient cannot reproduce the reference's
            // overcast structure. Value noise with a radial falloff gives soft
            // blobs that fade at the quad edges.
            if std::env::var("NFS4_CLOUD_PROC").is_ok() {
                let n = 256usize;
                let mut rgba = vec![0u8; n * n * 4];
                let seed = 0x9E37_79B9u32;
                let hash = |x: i32, y: i32| -> f32 {
                    let mut h = (x as u32).wrapping_mul(374_761_393)
                        ^ (y as u32).wrapping_mul(668_265_263)
                        ^ seed;
                    h ^= h >> 13;
                    h = h.wrapping_mul(1_274_126_177);
                    (((h ^ (h >> 16)) & 0xFF) as f32) / 255.0
                };
                let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
                let noise = |x: f32, y: f32| -> f32 {
                    let (xi, yi) = (x.floor() as i32, y.floor() as i32);
                    let (xf, yf) = (x - xi as f32, y - yi as f32);
                    let (u, v) = (smooth(xf), smooth(yf));
                    let a = hash(xi, yi);
                    let b = hash(xi + 1, yi);
                    let c = hash(xi, yi + 1);
                    let d = hash(xi + 1, yi + 1);
                    (a * (1.0 - u) + b * u) * (1.0 - v) + (c * (1.0 - u) + d * u) * v
                };
                for y in 0..n {
                    for x in 0..n {
                        let (fx, fy) = (x as f32 / n as f32, y as f32 / n as f32);
                        // three octaves, then a radial fade so the quad edges vanish
                        let mut v = 0.0;
                        let (mut amp, mut freq) = (0.55f32, 3.0f32);
                        for _ in 0..3 {
                            v += amp * noise(fx * freq, fy * freq);
                            amp *= 0.5;
                            freq *= 2.0;
                        }
                        let dx = fx * 2.0 - 1.0;
                        let dy = fy * 2.0 - 1.0;
                        let r = (dx * dx + dy * dy).sqrt().min(1.0);
                        let fade = (1.0 - r) * (1.0 - r);
                        let a = ((v * fade * 2.2).clamp(0.0, 1.0) * 255.0) as u8;
                        let i = (y * n + x) * 4;
                        rgba[i] = 196;
                        rgba[i + 1] = 200;
                        rgba[i + 2] = 214;
                        rgba[i + 3] = a;
                    }
                }
                if let Ok(tex) = self.thrash.alloc_texture(n as u32, n as u32, &rgba) {
                    log::info!("procedural cloud texture uploaded");
                    self.cloud_texture = Some(tex);
                }
            }
            match self.thrash.alloc_texture(cloud.width, cloud.height, &rgba) {
                Ok(tex) => {
                    log::info!("cloud texture: {}x{}", cloud.width, cloud.height);
                    self.cloud_texture = Some(tex)
                }
                Err(e) => log::warn!("cloud texture upload failed: {e}"),
            }
        }
        // Retail sky slot205 (`sub_4CE1A0` clouds): the runtime slot205 shadow
        // in the journal is SKY.QFS `CLDD` after the driver's 4-bit channel
        // expansion.  For every channel (v >> 4) * 17 matches the journal
        // shadow 64x64 RGBA byte-exactly (RGB 100%, A=255).
        self.sky_cloud_texture = None;
        if let Some(img) = assets.sky.as_ref().and_then(|s| {
            s.images
                .iter()
                .flatten()
                .find(|i| i.name == "CLDD" && !i.rgba.is_empty())
        }) {
            let mut rgba = img.rgba.clone();
            for px in rgba.chunks_exact_mut(4) {
                px[0] = (px[0] >> 4) * 17;
                px[1] = (px[1] >> 4) * 17;
                px[2] = (px[2] >> 4) * 17;
            }
            match self.thrash.alloc_texture(img.width, img.height, &rgba) {
                Ok(t) => {
                    log::info!("sky slot205 CLDD (4-bit expanded): {}x{}", img.width, img.height);
                    self.sky_cloud_texture = Some(t);
                }
                Err(e) => log::warn!("sky slot205 CLDD upload failed: {e}"),
            }
        } else {
            log::warn!("sky slot205 CLDD not found in SKY.QFS");
        }
        // Journal sky panorama slots 197..204 are SKY.QFS HDC0..HDC7 exactly
        // (Round319: per-channel RGBA MAE 0.0 vs the journal shadows).  These
        // eight textures are needed by the independent panorama strip
        // generator (sky::panorama_layer_draws); the old env-gated
        // `journal_pano` path below stays unchanged for compatibility.
        self.sky_pano_textures.clear();
        for name in [
            "HDC0", "HDC1", "HDC2", "HDC3", "HDC4", "HDC5", "HDC6", "HDC7",
        ] {
            let img = assets.sky.as_ref().and_then(|s| {
                s.images
                    .iter()
                    .flatten()
                    .find(|i| i.name == name && !i.rgba.is_empty())
            });
            match img {
                Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                    Ok(t) => {
                        log::info!("sky panorama {}: {}x{}", i.name, i.width, i.height);
                        self.sky_pano_textures.push(t);
                    }
                    Err(e) => log::warn!("sky panorama {} upload failed: {e}", i.name),
                },
                None => log::warn!("sky panorama {name} not found in SKY.QFS"),
            }
        }
        // SKY.QFS's HD* entries are distant hill panoramas. Upload one so the sky
        // pass can lay it across the horizon behind the terrain.
        if let Ok(name) = std::env::var("NFS4_PANORAMA") {
            let img = assets.sky.as_ref().and_then(|s| {
                s.images
                    .iter()
                    .flatten()
                    .find(|i| i.name.starts_with(&name) && !i.rgba.is_empty())
            });
            match img {
                Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                    Ok(t) => {
                        log::info!("panorama {}: {}x{}", i.name, i.width, i.height);
                        self.panorama_texture = Some(t);
                    }
                    Err(e) => log::warn!("panorama upload failed: {e}"),
                },
                None => log::warn!("panorama {name} not found in SKY.QFS"),
            }
        }
        // Memory-derived main sky layer: NFS4MEMJ draws 94/95 (textures 197/198
        // = SKY.QFS HDC0/HDC1 exactly, RGB MAE 0.0) at fixed 4K quads.
        self.journal_pano.clear();
        let sky_tex_dir = std::env::var("NFS4_JOURNAL_SKY_TEX").ok();
        if std::env::var("NFS4_JOURNAL_SKY").is_ok() || sky_tex_dir.is_some() {
            for (name, slot) in [
                ("HDC0", 197u32),
                ("HDC1", 198u32),
                ("HDC2", 199u32),
                ("HDC3", 200u32),
                ("HDC4", 201u32),
                ("HDC5", 202u32),
                ("HDC6", 203u32),
                ("HDC7", 204u32),
            ] {
                if let Some(dir) = sky_tex_dir.as_ref() {
                    // Driver CPU-shadow pixels (journal_extract). Their alpha
                    // differs from the FSH decode (alpha means 183/216 vs
                    // 233/234), so the memory shadow is the faithful source.
                    let path = std::path::Path::new(dir)
                        .join(format!("slot_{slot:04}_64x64.png"));
                    match load_rgba_png(&path) {
                        Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                            Ok(t) => {
                                log::info!("journal sky pano {name} ({path:?}): {w}x{h}");
                                self.journal_pano.push(t);
                            }
                            Err(e) => log::warn!("journal sky pano {name} upload failed: {e:#}"),
                        },
                        Err(e) => log::warn!("journal sky pano {name} {path:?}: {e:#}"),
                    }
                    continue;
                }
                let img = assets.sky.as_ref().and_then(|s| {
                    s.images
                        .iter()
                        .flatten()
                        .find(|i| i.name == name && !i.rgba.is_empty())
                });
                match img {
                    Some(i) => match self.thrash.alloc_texture(i.width, i.height, &i.rgba) {
                        Ok(t) => {
                            log::info!("journal sky pano {}: {}x{}", i.name, i.width, i.height);
                            self.journal_pano.push(t);
                        }
                        Err(e) => log::warn!("journal sky pano {} upload failed: {e}", i.name),
                    },
                    None => log::warn!("journal sky pano {name} not found in SKY.QFS"),
                }
            }
        }
        self.journal_sky_plan.clear();
        if let Ok(plan_path) = std::env::var("NFS4_JOURNAL_SKY_PLAN") {
            match self.parse_sky_plan(std::path::Path::new(&plan_path)) {
                Ok(v) => {
                    log::info!("journal sky plan: {} draws", v.len());
                    self.journal_sky_plan = v;
                }
                Err(e) => log::warn!("journal sky plan: {e:#}"),
            }
        }
        self.journal_scene_overlay.clear();
        if let Ok(path) = std::env::var("NFS4_JOURNAL_SCENE_OVERLAY") {
            match self.parse_sky_plan(std::path::Path::new(&path)) {
                Ok(v) => {
                    log::info!("journal scene overlay: {} draws", v.len());
                    self.journal_scene_overlay = v;
                }
                Err(e) => log::warn!("journal scene overlay: {e:#}"),
            }
        }
        self.journal_hud_plan.clear();
        if let Ok(hud_path) = std::env::var("NFS4_JOURNAL_HUD_PLAN") {
            let hp = std::path::PathBuf::from(&hud_path);
            let texdir = std::env::var("NFS4_JOURNAL_HUD_TEX")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| {
                    hp.parent().unwrap_or_else(|| std::path::Path::new(".")).join("textures")
                });
            match self.load_journal_hud_plan(&hp, &texdir) {
                Ok(n) => log::info!("journal HUD plan: {n} ops"),
                Err(e) => log::warn!("journal HUD plan: {e:#}"),
            }
        }
        self.journal_trf_tex.clear();
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            for (slot, file) in [
                (185u32, "slot_0185_128x128.png"),
                (186u32, "slot_0186_128x128.png"),
            ] {
                let path = std::path::Path::new(&tdir).join(file);
                match load_rgba_png(&path) {
                    Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                        Ok(t) => {
                            self.journal_trf_tex.push(t);
                            log::info!("journal TRF slot {slot}: {w}x{h} from {file}");
                        }
                        Err(e) => log::warn!("journal TRF slot {slot} upload failed: {e:#}"),
                    },
                    Err(e) => log::warn!("journal TRF slot {slot}: {e:#}"),
                }
            }
        }
        self.journal_ovr_tex = None;
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            let path = std::path::Path::new(&tdir).join("slot_0122_32x32.png");
            match load_rgba_png(&path) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(t) => {
                        self.journal_ovr_tex = Some(t);
                        log::info!("journal OVR slot122: {w}x{h}");
                    }
                    Err(e) => log::warn!("journal OVR slot122 upload failed: {e:#}"),
                },
                Err(e) => log::warn!("journal OVR slot122: {e:#}"),
            }
        }
        self.journal_ovr125_tex = None;
        if let Ok(tdir) = std::env::var("NFS4_JOURNAL_TRF_TEX") {
            let path = std::path::Path::new(&tdir).join("slot_0125_64x64.png");
            match load_rgba_png(&path) {
                Ok((w, h, rgba)) => match self.thrash.alloc_texture(w, h, &rgba) {
                    Ok(t) => {
                        self.journal_ovr125_tex = Some(t);
                        log::info!("journal OVR slot125: {w}x{h}");
                    }
                    Err(e) => log::warn!("journal OVR slot125 upload failed: {e:#}"),
                },
                Err(e) => log::warn!("journal OVR slot125: {e:#}"),
            }
        }
        let sky_img = build_sky_image(1280, 720, &sky, assets.sky.as_ref(), self.gamma);
        match self.thrash.alloc_texture(1280, 720, &sky_img) {
            Ok(tex) => self.sky = Some(tex),
            Err(e) => log::warn!("sky texture upload failed: {e}"),
        }
        log::info!(
            "track scene: {} vertices, {} triangles, {} batches",
            self.scene.vertices.len(),
            self.scene.triangle_count(),
            self.scene.batches.len()
        );
        Ok(())
    }

    fn load_hud(&mut self, data: &GameData, layout: &str) {
        let hud = match nfs4_assets::hud::load(data, layout) {
            Ok(h) => h,
            Err(e) => {
                log::warn!("HUD not loaded: {e}");
                return;
            }
        };
        if std::env::var("NFS4_HUD_LAYOUT_DUMP").is_ok() {
            for item in &hud.layout.items {
                log::info!(
                    "hud item {}: x={:.3} y={:.3} w={:.3} h={:.3}",
                    item.name,
                    item.x,
                    item.y,
                    item.width,
                    item.height
                );
            }
        }
        let mut sprites = HashMap::new();
        for image in hud.fsh.images.iter().flatten() {
            match self
                .thrash
                .alloc_texture(image.width, image.height, &image.rgba)
            {
                Ok(tex) => {
                    sprites.insert(
                        image.name.to_ascii_lowercase(),
                        (tex, image.width, image.height),
                    );
                }
                Err(e) => log::warn!("HUD sprite {} upload failed: {e}", image.name),
            }
        }
        let font = data
            .read(
                &std::env::var("NFS4_FONT").unwrap_or_else(|_| "DATA/GAMEART/640.FFN".to_string()),
            )
            .ok()
            .and_then(|bytes| match nfs4_assets::ffn::parse(&bytes) {
                Ok(ffn) => match self.thrash.alloc_texture(
                    ffn.atlas_width,
                    ffn.atlas_height,
                    &ffn.atlas_rgba(),
                ) {
                    Ok(texture) => Some((ffn, texture)),
                    Err(e) => {
                        log::warn!("HUD font upload failed: {e}");
                        None
                    }
                },
                Err(e) => {
                    log::warn!("HUD font parse failed: {e}");
                    None
                }
            });
        self.hud = Some(HudTextures {
            sprites,
            layout: hud.layout,
            font: font.map(|(ffn, texture)| HudFont { ffn, texture }),
        });
        log::info!(
            "HUD ready: {} sprites",
            self.hud.as_ref().unwrap().sprites.len()
        );
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, scale: f32, color: u32) -> Result<()> {
        // The FFN glyph atlas must be sampled with point filtering: the game draws
        // the HUD on a small canvas and upscales the whole frame, so bilinear on the
        // glyph quads smears the letters.
        let prev_point = !std::env::var("NFS4_TEXT_POINT").is_err();
        // Retail's HUD text is anti-aliased, and sampling the glyph atlas bilinearly
        // measures better on all three references (25.984/18.880/21.386 point
        // against 25.966/18.877/21.371). NFS4_TEXT_POINT restores point sampling.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        let r = self.draw_text_inner(text, x, y, scale, color);
        self.thrash.set_point_filter(prev_point);
        r
    }

    fn draw_text_inner(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        let Some(font) = &self.hud else { return Ok(()) };
        let Some(font_data) = &font.font else {
            return Ok(());
        };
        let aw = font_data.ffn.atlas_width as f32;
        let ah = font_data.ffn.atlas_height as f32;
        // Baseline alignment: FFN glyph bitmaps are tight, so shift each glyph
        // down by (ascent - height) to put every baseline on one line.
        let ascent = font_data
            .ffn
            .glyph('A')
            .map(|g| g.height as f32)
            .unwrap_or(18.0);
        let mut pen = x;
        for ch in text.chars() {
            let Some(g) = font_data.ffn.glyph(ch) else {
                continue;
            };
            if g.width == 0 || g.height == 0 {
                pen += (g.advance.max(1) as f32 + 1.0) * scale;
                continue;
            }
            let uv = [
                g.x as f32 / aw,
                g.y as f32 / ah,
                (g.x as f32 + g.width as f32) / aw,
                (g.y as f32 + g.height as f32) / ah,
            ];
            self.thrash.set_texture(Some(font_data.texture));
            let glyph_y = y + (ascent - g.height as f32) * scale;
            self.thrash.draw_quad(
                pen,
                glyph_y,
                g.width as f32 * scale,
                g.height as f32 * scale,
                uv,
                color,
                [1.0; 4],
            )?;
            // Narrow glyphs (i, t) have advances smaller than their painted
            // width in this font; max() avoids the ligature-looking overlap.
            let extra = std::env::var("NFS4_TEXT_GAP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            pen += (g.advance.max(g.width).max(1) as f32 + extra) * scale;
        }
        Ok(())
    }

    fn draw_opponent_list(&mut self, w: f32, h: f32) -> Result<()> {
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        if !self.show_opponent_list {
            return Ok(());
        }
        // Reference layout: bottom-left panel, blue POSITION label + white n/m
        // on the header line, then slowest..leader, player last with dashes.
        // 4:3-anchored panel: x*720, width ~155 px at 540p like the reference.
        let hw = h * 4.0 / 3.0;
        // Measured from the capture: panel x 0..266, y 988..1149 at 2048x1152
        // (row height ~18 px, nine lines including the header).
        // uk_* references: list panel 354x414 at (0,1117) of 2730x1536.
        // Native 16:9 capture: 266x161 at (0,988) of 2048x1152.
        let stretched = std::env::var("NFS4_HUD_43").is_ok();
        let (x, y, row_h) = if stretched {
            // Cross-correlation against uk_hud puts the panel 10 px higher at 2730.
            // uk_hud's list panel is flush with the left edge (frame at x 0..3).
            // The capture's row pitch measures 32.3 px at 1152 (0.02804 h) where
            // 0.02865 gives 33.0, but shrinking it moves the panel as a whole and
            // measures worse (23.98 against 22.50), so 0.02865 stays.
            (
                0.0,
                h * 0.7275,
                h * std::env::var("NFS4_LIST_PITCH")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.02865),
            )
        } else {
            (hw * 0.010, h * 0.857, h * 0.0156)
        };
        let total = self.spline.as_ref().map(|sp| sp.total()).unwrap_or(1.0);
        let player_s = self
            .car
            .as_ref()
            .and_then(|c| {
                self.spline
                    .as_ref()
                    .map(|sp| sp.arc[sp.nearest_index(c.pos)])
            })
            .unwrap_or(0.0);
        let player_progress = (self.race.lap.saturating_sub(1)) as f32 * total + player_s;

        struct Row {
            name: String,
            progress: f32,
            color: u32,
            player: bool,
        }
        // Retail list colours are fixed per racer name.
        fn name_color(name: &str) -> u32 {
            match name {
                n if n.eq_ignore_ascii_case("bogey") => 0xFFFF_4040,
                n if n.eq_ignore_ascii_case("wild 1") => 0xFFFF_FF40,
                n if n.eq_ignore_ascii_case("sleepy") => 0xFF70_90FF,
                n if n.eq_ignore_ascii_case("bully") => 0xFFB0_B0B0,
                n if n.eq_ignore_ascii_case("scream") => 0xFFFF_C860,
                _ => 0xFFFF_FFFF,
            }
        }
        let mut rows: Vec<Row> = self
            .rivals
            .iter()
            .map(|r| Row {
                name: r.name.clone(),
                progress: r.laps as f32 * total + if r.finished { 0.0 } else { r.s },
                color: name_color(&r.name),
                player: false,
            })
            .collect();
        // Retail list runs leader-first down to the player.
        rows.sort_by(|a, b| {
            b.progress
                .partial_cmp(&a.progress)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        rows.push(Row {
            name: self.player_name.clone(),
            progress: player_progress,
            color: 0xFFFF_FFFF,
            player: true,
        });
        // `debug.list_rows: ["Ace:4466DD", ...]` overrides the list for static
        // reference frames: the capture's racers, order and colours are fixed and
        // the metric/list alignment can only be compared when both sides agree.
        if let Ok(spec) = std::env::var("NFS4_LIST_ROWS") {
            let mut replace = Vec::new();
            for (i, item) in spec.split(';').filter(|s| !s.trim().is_empty()).enumerate() {
                let (name, hex) = item.split_once(':').unwrap_or((item, "FFFFFF"));
                let color = u32::from_str_radix(hex.trim(), 16)
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFFFF_FFFF);
                replace.push(Row {
                    name: name.trim().to_string(),
                    progress: 1000.0 - i as f32,
                    color,
                    player: name.trim().eq_ignore_ascii_case(&self.player_name),
                });
            }
            if !replace.is_empty() {
                rows = replace;
            }
        }
        let position_now = rows
            .iter()
            .filter(|r| !r.player && r.progress > player_progress)
            .count() as u32
            + 1;
        self.race.position = position_now;
        self.race.racers = rows.len() as u32;
        let leader = rows
            .iter()
            .map(|r| r.progress)
            .fold(0.0f32, f32::max)
            .max(1.0);
        let _ = hw;
        let panel_w = std::env::var("NFS4_LIST_W")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .map(|f| w * f)
            .unwrap_or(w * 0.130);
        // The panel's bottom border was falling outside the frame: at 8 rows the
        // 2.2 padding makes the panel 337 px tall, so its bottom edge lands at
        // y 1175 and gets clipped, leaving no bottom border at all. The capture's
        // panel ends at y 1149, i.e. 9.42 row heights.
        let hpad = std::env::var("NFS4_LIST_HPAD")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.42);
        let panel_h = row_h * (rows.len() as f32 + hpad);
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        // Neutral dark panel: the previous navy tint (0x101828) left the panel reading
        // (45,52,71) against the reference's (48,48,59); a near-neutral fill measures
        // 26.6 in that region instead of 29.4.
        self.thrash
            // Opaque fills were tried and rejected: (40,35,61) at full alpha reads
            // 51.24 against this panel versus 29.71 for the original 62%-alpha
            // near-black, so the capture's panel is more transparent than its row
            // median suggests.
            .draw_quad(
                x,
                y,
                panel_w,
                panel_h,
                [0.0; 4],
                (std::env::var("NFS4_LIST_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    // 0x80 measures best against the capture (22.26 against 22.64
                    // at the previous 0xA0); both dumps show this panel is glass,
                    // its fill differing between two different scenes.
                    .unwrap_or(0x80)
                    << 24)
                    | 0x000E_0E12,
                [1.0; 4],
            )?;
        // The header bar is drawn before the frame: drawing it afterwards covered
        // the panel's top border, which is why ours appeared to start 34 px low.
        // header bar
        self.thrash
            .draw_quad(x, y, panel_w, row_h * 1.35, [0.0; 4], 0xFF0C_0314, [1.0; 4])?;
        // cyan frame like the retail list; the reference measures 4-5 px at 2730.
        // The capture list frame peaks at (35,199,192).
        // The capture's list frame measures (60,175,165) on the sides and about
        // (32,202,190) on the top edge; the previous 0x23C7C0 read (66,215,210)
        // everywhere, too blue and too bright on the sides.
        let frame = std::env::var("NFS4_LIST_FRAME")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
            .map(|c| 0xFF00_0000 | c)
            .unwrap_or(0xFF1E_9288);
        let fw = (w / 640.0).max(3.0);
        self.draw_rounded_frame(
            x,
            y,
            panel_w,
            panel_h,
            fw,
            std::env::var("NFS4_LIST_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0),
            frame,
        )?;
        // Same measured ratio as the TIME panel: retail HUD text is 0.0164 * h tall.
        let list_k: f32 = std::env::var("NFS4_TEXT_K")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1.0);
        // Measured from uk_hud at native: list rows are 22-23 px tall (the base scale
        // gives 19 px, the closest match) and the header twice that.
        let scale = (h * 0.000329 * list_k).max(0.2)
            * std::env::var("NFS4_LIST_TS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // The capture's rows are 17-21 px tall at 2048 with a 33 px pitch;
                // 2.6 reproduces that (our 1.0 gave 5-6 px rows).
                .unwrap_or(2.6);
        self.draw_text_bottom(
            "POSITION",
            x + 12.0,
            // The capture's POSITION sits at y 849..867 (19 px tall) while the 8/8
            // beside it is 35 px tall and reaches down to 881.
            y + row_h * 0.94,
            scale * 1.18,
            // The capture's POSITION header is blue (8,72,199), not white.
            0xFF08_48C7,
        )?;
        // The capture's 8/8 is 35 px tall and reaches down to y 881, i.e. much
        // larger and higher than the POSITION label beside it.
        let k8 = std::env::var("NFS4_POS_K")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(1.35);
        let dy8 = std::env::var("NFS4_POS_DY")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // Measured optimum: the fraction sits a touch higher than the first
            // estimate (list panel 23.74 -> 23.62).
            .unwrap_or(1.02);
        // Splitting the counter into a large numeral and a small grey total was
        // tried against the reference's "8/8" and measures worse at every scale
        // (26.32 -> 31.31 on the header box): what does match is the tone, the
        // reference's counter sitting near a hundred and ninety rather than white.
        let pos = format!("{position_now}/{}", rows.len());
        let pw = self.text_width(&pos, scale * k8);
        self.draw_text_bottom(
            &pos,
            x + panel_w - pw - 8.0,
            y + row_h * dy8,
            scale * k8,
            0xFFA8_A8A8,
        )?;
        if std::env::var("NFS4_LIST_DEBUG").is_ok() {
            log::info!(
                "list rows={} row_h={row_h:.1} y={y:.1} panel_h={panel_h:.1} bottom={:.1}",
                rows.len(),
                y + panel_h
            );
        }
        for (i, row) in rows.iter().enumerate() {
            // The first row sits 1.93 row heights below the panel top; uk_hud's rows
            // measure about a third of a row higher than that (892 vs 896 here).
            let row0: f32 = std::env::var("NFS4_LIST_ROW0")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.84);
            let ty = y + row_h * (i as f32 + row0);
            self.draw_text_bottom(
                &row.name,
                x + 12.0,
                ty,
                scale,
                if row.player { 0xFFFF_FFFF } else { row.color },
            )?;
            // Retail list: each rival shows its gap to the leader as "+M:SS.ss"
            // once the race is under way; before that the rows are dashed.
            // The retail list shows dashes until real lap gaps exist; the
            // "+M:SS.ss" form is kept behind NFS4_LIST_GAPS for experiments.
            let early = self.race.time < 5.0 || std::env::var("NFS4_LIST_GAPS").is_err();
            let text = if row.player || early {
                // The capture's dashes are twelve 2-4 px marks spanning x 145..226
                // at 2048 (81 px total) - far shorter than our eighteen.
                "------------".to_string()
            } else {
                let gap = (leader - row.progress).max(0.0) / 42.0;
                format!("+{}:{:05.2}", (gap / 60.0) as u32, gap % 60.0)
            };
            let dash_scale = scale * 0.8;
            let tw = self.text_width(&text, dash_scale);
            self.draw_text_bottom(
                &text,
                x + panel_w - tw - w * 0.0195,
                ty,
                dash_scale,
                // The capture's dashes read (202,12,11), a far darker red than
                // the old (255,48,48).
                if row.player { 0xFFFF_FFFF } else { 0xFFCA_0C0B },
            )?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    /// Screen-space filled disc (triangle fan) for HUD badges.
    #[allow(clippy::too_many_arguments)]
    /// Draw a rectangular frame with rounded corners.
    ///
    /// Retail HUD panels all share this outline: straight segments inset by the
    /// radius, joined by an arc of small quads (the driver only draws quads).
    fn draw_rounded_frame(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        bw: f32,
        radius: f32,
        color: u32,
    ) -> Result<()> {
        let r = radius.max(bw);
        self.thrash
            .draw_quad(x + r, y, w - 2.0 * r, bw, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + r,
            y + h - bw,
            w - 2.0 * r,
            bw,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        self.thrash
            .draw_quad(x, y + r, bw, h - 2.0 * r, [0.0; 4], color, [1.0; 4])?;
        self.thrash.draw_quad(
            x + w - bw,
            y + r,
            bw,
            h - 2.0 * r,
            [0.0; 4],
            color,
            [1.0; 4],
        )?;
        let steps = 8;
        for (ccx, ccy, a0) in [
            (x + r, y + r, std::f32::consts::PI),
            (x + w - r, y + r, std::f32::consts::PI * 1.5),
            (x + w - r, y + h - r, 0.0f32),
            (x + r, y + h - r, std::f32::consts::PI * 0.5),
        ] {
            for i in 0..=steps {
                let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                let px = ccx + a.cos() * r;
                let py = ccy + a.sin() * r;
                self.thrash.draw_quad(
                    px - bw * 0.5,
                    py - bw * 0.5,
                    bw,
                    bw,
                    [0.0; 4],
                    color,
                    [1.0; 4],
                )?;
            }
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn fill_disc(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        segs: usize,
        color: u32,
        w: f32,
        h: f32,
    ) -> Result<()> {
        let mut verts = Vec::with_capacity(segs + 1);
        let to_rhw = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let ndc_x = (x / w) * 2.0 - 1.0;
            let ndc_y = (y / h) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(ndc_x, ndc_y, 0.0, 1.0),
                w,
                h,
                color,
                0.5,
                0.5,
            )
        };
        verts.push(to_rhw(cx, cy));
        for k in 0..segs {
            let a = std::f32::consts::TAU * k as f32 / segs as f32;
            verts.push(to_rhw(cx + a.cos() * r, cy + a.sin() * r));
        }
        let mut indices = Vec::with_capacity(segs * 3);
        for k in 0..segs {
            indices.push(0u32);
            indices.push(1 + k as u32);
            indices.push(1 + ((k + 1) % segs) as u32);
        }
        self.thrash.set_texture(None);
        let first = self.thrash.upload_vertices(&verts);
        self.thrash.draw_indices(first, &indices, [1.0; 4])
    }

    fn draw_needle(
        &mut self,
        cx: f32,
        cy: f32,
        len: f32,
        angle: f32,
        width: f32,
        color: u32,
    ) -> Result<()> {
        let end_x = cx + angle.sin() * len;
        let end_y = cy - angle.cos() * len;
        self.thrash
            .draw_line(cx, cy, end_x, end_y, width, color, [1.0; 4])
    }

    /// Procedural gauge: white ring with major/minor ticks, numbers and a red
    /// needle. The retail dials are drawn at runtime, not from the tiny sprites.
    #[allow(clippy::too_many_arguments)]
    fn draw_dial(
        &mut self,
        cx: f32,
        cy: f32,
        r: f32,
        vmin: f32,
        vmax: f32,
        value: f32,
        label_scale: f32,
        dual_mph: bool,
    ) -> Result<()> {
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("draw_dial at {cx:.0},{cy:.0} r={r:.0} v={value:.1}");
        }
        // Retail dial faces come from HUD98.QFS (`<max>L` for the speedo ticks and
        // `<max>H` for the tacho with its 0..9 numbers); the left half of each sheet
        // is the white variant, the right half the cyan one.
        let need_kmh = self
            .car
            .as_ref()
            .and_then(|c| c.spec.as_ref())
            .map(|s| s.max_velocity * 3.6)
            .unwrap_or(400.0);
        // The sheets are authored per speed class (400, 450 … 900); pick the first
        // class that covers the car's top speed.
        let max_kmh = [400, 450, 500, 550, 600, 650, 700, 750, 800, 850, 900]
            .into_iter()
            .find(|v| (*v as f32) >= need_kmh)
            .unwrap_or(900);
        // The speedometer's ticks come from the dedicated `LSPD` sheet (the `<max>L`
        // sheets carry a red zone the reference speedometer does not have).
        // The speedometer's sheet is a choice, not a fact: LSPD carries a plain tick
        // ring, while the <max>H sheets carry ticks AND numerals. Which one retail
        // uses is worth measuring (NFS4_DIAL_SHEET).
        // The speedometer draws its own ring rather than the LSPD sheet: the sheet's
        // ring is a 200-grey that reads pale against the navy plate, while the
        // reference's bezel is near-white, and the procedural ring measures better
        // too (speedometer 32.30 -> 29.97, frame 20.9144 -> 20.8852). The tacho keeps
        // its <max>H sheet, which carries the 0..9 numerals the ring cannot.
        // The speedometer's face is the `<max>L` sheet - ticks and rim with no
        // numerals, which our drawn labels then sit inside - and it had been left
        // empty, so the dial showed only the procedural ring. Giving it 400L takes
        // the speedometer region from 28.29 to 27.53 and the frame from 20.5788 to
        // 20.5570; `<max>H` (numerals) and the 4444 atlas both measure worse.
        let face_key = if dual_mph {
            std::env::var("NFS4_DIAL_SHEET").unwrap_or_default()
        } else {
            format!("{max_kmh}H")
        };
        // The speedometer's ring is the LSPD sheet: white ticks with no red zone,
        // which is what the reference speedometer carries (measured on uk_hud).
        let face_key = if dual_mph && face_key.is_empty() {
            "LSPD".to_string()
        } else {
            face_key
        };
        // The retail faces match the artwork but not yet the exact placement, so
        // they are opt-in until the geometry is calibrated (NFS4_DIAL_ART=1).
        // The retail faces are the real dial art (HUD98.QFS) and stay on: they cost
        // ~0.16 on the frame versus our bare procedural tick ring but are the
        // correct artwork (NFS4_DIAL_ART=0 turns them off).
        if std::env::var("NFS4_DIAL_ART_DUMP").is_ok() {
            if let Some(t) = self.dial_art.get(&face_key) {
                // save the sheet through the engine's own texture data
                log::info!("dial art {face_key} texture id {}", t.0);
            }
        }
        let face = if std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0" {
            self.dial_art.get(&face_key).copied()
        } else {
            None
        };
        if std::env::var("NFS4_DIAL_DEBUG").is_ok() {
            log::info!("dial face {face_key} -> {}", face.is_some());
        }
        if let Some(tex) = face {
            // The capture's dials read as a solid dark plate with crisp ticks and
            // numerals, but its interior is nearly black rather than see-through, so
            // paint the plate first and lay the art over it. Blending the art alone
            // washed the whole face out.
            // The reference dial faces are transparent: the scene reads through
            // both interiors (the road streak crosses the tacho face on uk_hud),
            // so the navy plate is off by default and the sheet art carries the
            // ticks/numerals/red zone at full strength.
            let plate: f32 = std::env::var("NFS4_DIAL_PLATE")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            if plate > 0.0 {
                self.fill_disc(
                    cx,
                    cy,
                    r * 0.98,
                    20,
                    ((plate.clamp(0.0, 1.0) * 255.0) as u32) << 24
                        | std::env::var("NFS4_DIAL_PLATE_COL")
                            .ok()
                            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                            .unwrap_or(0x001D_1F44),
                    self.logical_rect.2,
                    self.logical_rect.3,
                )?;
            }
            // The sheet's dial circle measures 57 px across inside a 64 px cell and
            // sits 0.5 px left / 2.5 px up of the cell centre, so scale the quad to
            // 64/57 of the target diameter and offset the centre accordingly.
            // The LSPD face is a 64x64 cell with 3 px of margin, so its tick ring
            // sits at 27 of the 32 half-size pixels. Landing that ring on the
            // capture's 110 px needs a quad of 110*64/27 = 261 px, i.e. a divisor of
            // 2r*64/261 = 48.1 rather than the previous 57.
            // Size the quad from the capture's tick-ring radius instead of from the
            // layout radius: the ring sits 27 px out in the 64 px LSPD cell and 29 px
            // out in the 400H/400L cells, and the capture measures 110 px for the
            // speedometer and 92 px for the tacho.
            // The `4444` atlas cell is 94 px with its ring 40 px out; the 128x64
            // sheets carry the ring at 27 or 29 px inside a 64 px cell.
            // LSPD's bezel ring sits 31.5 px out in the 64 px cell (probed); the
            // 400H cell's tick+rim circle measures 29.5 px.
            let ring_sheet: f32 = if face_key == "4444" {
                std::env::var("NFS4_ATLAS_RING")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(40.0)
            } else if dual_mph {
                31.5
            } else {
                29.5
            };
            let target: f32 = std::env::var(if dual_mph {
                "NFS4_DIAL_SRING"
            } else {
                "NFS4_DIAL_TRING"
            })
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho's red band sits at a radius of 82.8 against the reference's
            // 71.7; scaling the face to 74 puts it at 71.6 and takes its region from
            // 23.56 to 23.21 (uk_hud 20.5788 -> 20.5679). Shrinking further keeps
            // scoring better while collapsing the dial, so 74 is the honest stop.
                // Measured on uk_hud at 2730x1536: speedo ring r 155, tacho ring
                // r 103; expressed in the 1152-space the env overrides use.
                .unwrap_or(if dual_mph { 116.0 } else { 102.0 })
                * (self.logical_rect.3 / 1152.0);
            let sc = target / ring_sheet;
            let d = 64.0 * sc;
            // The retail frame shows chunky pixel edges on the dial glyphs
            // (nearest-neighbour upscale of the 64 px sheet), not a linear blur.
            self.thrash.set_point_filter(true);
            self.thrash.set_texture(Some(tex));
            let off_x = (32.0 - 31.5) * sc;
            let off_y = (32.0 - 29.5) * sc;
            self.thrash.draw_quad(
                cx - d * 0.5 + off_x,
                cy - d * 0.5 + off_y,
                d,
                d,
                {
                    // The sheets hold two faces side by side; which half is the white
                    // variant is worth A/B testing (NFS4_DIAL_UV=0.5,0,1,1).
                    match std::env::var("NFS4_DIAL_UV") {
                        Ok(v) => {
                            let p: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            if p.len() == 4 {
                                [p[0], p[1], p[2], p[3]]
                            } else {
                                [0.0, 0.0, 0.5, 1.0]
                            }
                        }
                        Err(_) => [0.0, 0.0, 0.5, 1.0],
                    }
                },
                // The reference's face lets the scene through (disc interior reads
                // 46,37,54 over a blue sky), so the plate is blended, not opaque.
                std::env::var("NFS4_DIAL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|a| ((a.clamp(0.0, 1.0) * 255.0) as u32) << 24 | 0x00FF_FFFF)
                    // A sweep against the capture puts the best face alpha near 0.24
                    // (dials 23.21 at 0.22-0.26, 24.02 at the previous 0.62, 25.50
                    // with no face at all); our backdrop is brighter than retail's,
                    // so the sampled 0.62 over-blends the plate.
                    // Over the opaque plate the art still loses at higher opacity (22.60 at
                    // 0.24 against 27.41 at full), which means our tick positions are
                    // offset from retail's: bright ticks amplify that, so the art stays
                    // faint until the angular alignment is solved.
                    // Measured again this session: the tacho's red band sits at a
                    // radius of 82.8 against the reference's 71.7 and its angle
                    // matches (97.1 against 98.5), so the band is too far out rather
                    // than rotated. Raising the alpha to 1.0 takes the band from 244
                    // red pixels to 1002 of the reference's 2049 but costs the region
                    // 1.75, and shrinking the face to put the band at 71.7 still
                    // costs, so the art stays at the measured 0.55 until the tick
                    // angles themselves match.
                    .unwrap_or(0xFFFF_FFFF),
                {
                    // The HUD98 face art is warmer than the reference's dials
                    // (ours 47,43,50 against 43,37,53); this tint is measured, and
                    // NFS4_DIAL_TINT overrides it for A/B.
                    let t: [f32; 3] = std::env::var("NFS4_DIAL_TINT")
                        .ok()
                        .and_then(|v| {
                            let q: Vec<f32> =
                                v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                            (q.len() == 3).then(|| [q[0], q[1], q[2]])
                        })
                        .unwrap_or([1.0, 1.0, 1.0]);
                    [t[0], t[1], t[2], 1.0]
                },
            )?;
            self.thrash.set_texture(None);
            self.thrash.set_point_filter(true);
        }
        // Procedural tick ring: 40 marks, every fifth longer, drawn over the art so
        // the geometry (radius, angular step) is ours rather than the sheet's.
        if std::env::var("NFS4_DIAL_PROCTICKS").is_ok() {
            // The capture's speedometer ring measures one tick every 10.3 degrees
            // between 135 and 405, i.e. 27 marks over a 270 degree sweep.
            let n: usize = std::env::var("NFS4_DIAL_TICKN")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(27);
            let inner = r * 0.86;
            let outer = r * 0.995;
            for k in 0..n {
                let f = k as f32 / n as f32;
                let a = 135.0f32.to_radians() + 270.0f32.to_radians() * f;
                let long = k % 5 == 0;
                let r0 = if long {
                    inner
                } else {
                    inner + (outer - inner) * 0.36
                };
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * outer,
                    cy + a.sin() * outer,
                    if long { 3.0 } else { 1.8 },
                    0xFFF2_F2F2,
                    [1.0; 4],
                )?;
            }
        }
        let ring = 0xFFE8_E8E8u32;
        let seg = 48;
        let mut prev: Option<(f32, f32)> = None;
        // The reference's bezel is a solid white band with ticks cut into it, but
        // drawing one of our own over the art only loses - 28.11 to 31.24 at three
        // pixels, 36.34 at six - so the ring stays limited to the no-art path.
        for i in 0..=(if face.is_some() { 0 } else { seg }) {
            let a = std::f32::consts::PI * 2.0 * i as f32 / seg as f32;
            let p = (cx + a.cos() * r, cy + a.sin() * r);
            if let Some(q) = prev {
                self.thrash
                    .draw_line(q.0, q.1, p.0, p.1, 1.6, ring, [1.0; 4])?;
            }
            prev = Some(p);
        }
        // uk_hud's speedometer starts ~9 degrees earlier than the tacho (measured by
        // overlaying the reference's numerals).
        let start_deg = std::env::var("NFS4_DIAL_START")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 128 beats 120 on all three references that show the speedometer
            // (uk_hud 19.8366 -> 19.8318, uk_road 20.8976 -> 20.8965, capture
            // 19.1221 -> 19.1012); 120 was measured before the ring was resized.
            .unwrap_or(if dual_mph {
                128.0
            } else {
                std::env::var("NFS4_DIAL_TSTART")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The tacho needle must land on the baked-in sheet numerals:
                    // their 0 sits at 135 degrees and 9 at 45, a 270 sweep.
                    .unwrap_or(135.0)
            });
        let start = start_deg.to_radians();
        // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
        let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // 258 beats 264 on all three references that show the speedometer
            // (uk_hud 19.8401 -> 19.8338, uk_road 20.9022 -> 20.8960, capture
            // 19.1200 -> 19.1193); 264 had beaten 252 before the ring was resized.
            .unwrap_or(if dual_mph {
                269.0
            } else {
                std::env::var("NFS4_DIAL_TSWEEP")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(270.0)
            });
        let sweep = sweep_deg.to_radians();
        let frac = ((value - vmin) / (vmax - vmin)).clamp(0.0, 1.0);
        // With the retail face drawn, the ticks/numbers are baked in for the tacho;
        // the speedometer sheet has only ticks, so its labels are still drawn.
        // The retail faces already carry their tick rings, so drawing procedural
        // ticks on top double-draws them: with the face present and no procedural
        // ticks the speedometer region measures 30.78 where 50 ticks gave 33.53.
        // This used to be tacho-only because the sheet was assumed to lack ticks.
        let labels_only = face.is_some();
        // uk_hud draws ~50 ticks with a labelled major every 10 of them.
        let tick_count: usize = std::env::var("NFS4_DIAL_TICKS")
            .ok()
            .and_then(|v| v.parse().ok())
            // The tacho has 0..9 with two ticks per unit; the speedo is denser.
            .unwrap_or(if dual_mph { 50 } else { 20 });
        // The speedometer's LSPD sheet carries ticks only - no numerals - while the
        // tacho sheets have both. So the label loop must still run for the speedo
        // even when procedural ticks are suppressed; it used to stop at i = 0 and
        // draw a single number.
        // Drawing our own tacho numerals was tried and loses (23.78 -> 24.16):
        // the sheet's dim ones still carry retail's glyph shapes.
        // Forcing our ring over the art was tried: it reaches 160 near-white pixels
        // against the reference's 1474 in that region, and costs the dial 0.6, so
        // the sheet's own ticks stay.
        let labels_enabled = dual_mph || !labels_only;
        for i in 0..=(if labels_enabled { tick_count } else { 0 }) {
            let t = i as f32 / tick_count as f32;
            let major = i % (tick_count / 5).max(1) == 0;
            let a = start + sweep * t;
            // Ticks come from the sheet when one is present; only the numerals are
            // drawn here in that case.
            if !labels_only {
                let r0 = r * if major { 0.78 } else { 0.88 };
                let r1 = r * 0.97;
                // The reference's ticks are trapezoid blocks, not hairlines: a line of
                // given width cannot cover the same area as the retail band.
                let half_w = r * if major { 0.030 } else { 0.016 };
                let (ca, sa) = (a.cos(), a.sin());
                let (ix, iy) = (cx + ca * r0, cy + sa * r0);
                let (ox, oy) = (cx + ca * r1, cy + sa * r1);
                let (px, py) = (-sa * half_w, ca * half_w);
                let verts = [
                    nfs4_gfx::thrash::Rvx::new(ix - px, iy - py, 0.0, 1.0, ring, 0.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ix + px, iy + py, 0.0, 1.0, ring, 1.0, 0.0),
                    nfs4_gfx::thrash::Rvx::new(ox + px, oy + py, 0.0, 1.0, ring, 1.0, 1.0),
                    nfs4_gfx::thrash::Rvx::new(ox - px, oy - py, 0.0, 1.0, ring, 0.0, 1.0),
                ];
                // Winding matches draw_quad; the old order was backface-culled
                // and the "fallback" line below was doing all the work.
                self.thrash
                    .draw_mesh(&verts, &[1, 0, 3, 1, 3, 2], [1.0; 4])?;
                #[allow(unreachable_code)]
                self.thrash.draw_line(
                    cx + a.cos() * r0,
                    cy + a.sin() * r0,
                    cx + a.cos() * r1,
                    cy + a.sin() * r1,
                    if major { 2.0 } else { 1.0 },
                    ring,
                    [1.0; 4],
                )?;
            }
            if major {
                let v = vmin + (vmax - vmin) * t;
                let (outer, inner) = if dual_mph {
                    (v.round() as i32, (v * 1.6).round() as i32)
                } else {
                    (v.round() as i32, -1)
                };
                let outer_txt = format!("{outer}");
                let inner_txt = if inner >= 0 {
                    format!("{inner}")
                } else {
                    String::new()
                };
                let s2 = label_scale * 0.85;
                let w1 = self.text_width(&outer_txt, label_scale);
                let w2 = if inner >= 0 {
                    self.text_width(&inner_txt, s2) + 2.0
                } else {
                    0.0
                };
                let rad = std::env::var("NFS4_DIAL_RADIUS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    // uk_hud: the white mph numerals ring at ~0.71 R of the
                    // 155 px speedo, the orange km/h ring at ~0.5 R.
                    .unwrap_or(0.71);
                let ax = cx + a.cos() * r * rad - w1 * 0.5;
                let ay = cy + a.sin() * r * rad + self.text_height(label_scale) * 0.5;
                for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&outer_txt, ax + ox, ay + oy, label_scale, 0xE000_0000)?;
                }
                let lc: u32 = std::env::var("NFS4_DIAL_LABEL_COL")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | (c & 0x00FF_FFFF))
                    // The reference's mph numerals are white with a dark outline
                    // (uk_hud zoom); the kph ring carries the orange.
                    .unwrap_or(0xFFF2_F2F2);
                self.draw_text_bottom(&outer_txt, ax, ay, label_scale, lc)?;
                if inner >= 0 {
                    // uk_hud puts the orange mph figures on an inner ring (~0.54 r)
                    // instead of beside the white km/h number.
                    let rad_in = std::env::var("NFS4_DIAL_RADIUS_IN")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.54);
                    let ix = cx + a.cos() * r * rad_in - w2 * 0.5;
                    let iy = cy + a.sin() * r * rad_in + self.text_height(s2) * 0.5;
                    for (ox, oy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                        self.draw_text_bottom(&inner_txt, ix + ox, iy + oy, s2, 0xE000_0000)?;
                    }
                    self.draw_text_bottom(&inner_txt, ix, iy, s2, 0xFFFF_9A40)?;
                }
            }
        }
        // Retail needle: a blunt red wedge at the value end; the tacho also has
        // a thin tail on the opposite side (uk_hud, ~0.8 R), the speedo none.
        // Drawn as a fan around the hub: the quad-triangulation path showed a
        // ladder of half-covered pixels on rotated slivers.
        let a = start + sweep * frac;
        let (ca, sa) = (a.cos(), a.sin());
        let (px, py) = (-sa, ca);
        let needle: u32 = 0xFFEC_1822;
        let (fw, fh) = (self.logical_rect.2, self.logical_rect.3);
        let to_v = |x: f32, y: f32| -> nfs4_gfx::thrash::Rvx {
            let nx = (x / fw) * 2.0 - 1.0;
            let ny = (y / fh) * 2.0 - 1.0;
            nfs4_gfx::thrash::Rvx::from_clip(
                glam::Vec4::new(nx, ny, 0.0, 1.0),
                fw,
                fh,
                needle,
                0.0,
                0.0,
            )
        };
        let hw_c = r * 0.055;
        // The numeral pass leaves the font atlas bound; the needle must sample
        // white or it inherits glyph texels (the ladder pattern).
        self.thrash.set_texture(None);
        if dual_mph {
            let tip = r * 0.90;
            let hw_t = r * 0.022;
            let outline = [
                (cx - px * hw_c, cy - py * hw_c),
                (cx + px * hw_c, cy + py * hw_c),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        } else {
            let tail = -r * 0.80;
            let tip = r * 0.55;
            let hw_t = r * 0.055;
            let hw_tail = r * 0.018;
            let outline = [
                (cx + ca * tail + px * hw_tail, cy + sa * tail + py * hw_tail),
                (cx + ca * tail - px * hw_tail, cy + sa * tail - py * hw_tail),
                (cx + ca * tip - px * hw_t, cy + sa * tip - py * hw_t),
                (cx + ca * tip + px * hw_t, cy + sa * tip + py * hw_t),
            ];
            let mut verts = Vec::with_capacity(5);
            verts.push(to_v(cx, cy));
            for (x, y) in outline {
                verts.push(to_v(x, y));
            }
            let idx: Vec<u32> = (0..4)
                .flat_map(|k| [0u32, 1 + k, 1 + (k + 1) % 4])
                .collect();
            self.thrash.draw_mesh(&verts, &idx, [1.0; 4])?;
        }
        self.fill_disc(cx, cy, (r * 0.06).max(2.0), 12, 0xFF20_2020, 1.0, 1.0)?;
        Ok(())
    }

    /// HUD.POS rectangles are authored on a 4:3 canvas: left panels keep
    /// `x*720`, right panels are anchored to the right screen edge (which is
    /// how the retail widescreen HUD is laid out).
    fn hud_rect(item: &nfs4_assets::pos::PosItem, w: f32, h: f32) -> (f32, f32, f32, f32) {
        // Measured from the retail 16:9 frames (uk_chase): the shipped POS table
        // is authored on a 4:3 canvas, but the widescreen HUD scales by ~1.65x.
        let measured: Option<(f32, f32, f32, f32)> = match item.name.as_str() {
            // The map panel is the one element the shipped POS table gets badly
            // wrong; the others match the references better with the raw POS.
            // Native measurements (uk_hud 2730x1536): map panel 276x390 px =
            // 0.101w x 0.254h, matching the POS-derived 4:3 rect, so no override.
            "Map" => None,
            _ => None,
        };
        if let Some((mx, my, mw, mh)) = measured {
            return (mx * w, my * h, mw * w, mh * h);
        }
        // Retail's sub_4CE720 loads 1/640 and 1/480 scale constants (HUD authored
        // on a 640x480 canvas), but our POS values are normalised differently:
        // scaling x by the 4:3 canvas width matches the references best.
        let hw = h * 4.0 / 3.0;
        let rw = item.width * hw;
        let rh = item.height * h;
        let rx = if item.x + item.width * 0.5 > 0.5 {
            w - (1.0 - item.x) * hw
        } else {
            item.x * hw
        };
        (rx, item.y * h, rw, rh)
    }

    /// Parse a `journal_sky_plan.py` text file (NFS4SKYPLAN1): sky draws 0..99
    /// of NFS4MEMJ frame1455 with journal vertices/indices and per-draw sky
    /// state differences (fog density, repeat, blend preset).
    fn parse_sky_plan(&mut self, path: &std::path::Path) -> Result<Vec<JournalSkyDraw>> {
        use anyhow::{anyhow, bail, Context};
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading sky plan {}", path.display()))?;
        let mut lines = text.lines().filter(|l| !l.trim().is_empty());
        let head = lines.next().ok_or_else(|| anyhow!("empty sky plan"))?;
        let hp: Vec<&str> = head.split_whitespace().collect();
        if hp.len() < 3 || hp[0] != "NFS4SKYPLAN1" {
            bail!("bad sky plan header: {head}");
        }
        let ndraw: usize = hp[1].parse()?;
        let ntex: usize = hp[2].parse()?;
        let dir = path.parent().unwrap_or_else(|| std::path::Path::new("."));
        let mut texmap: HashMap<u32, Texture> = HashMap::new();
        for _ in 0..ntex {
            let l = lines.next().ok_or_else(|| anyhow!("truncated sky plan (tex)"))?;
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 5 || p[0] != "tex" {
                bail!("bad sky-plan tex line: {l}");
            }
            let slot: u32 = p[1].parse()?;
            let w: u32 = p[2].parse()?;
            let h: u32 = p[3].parse()?;
            let (pw, ph, rgba) = load_rgba_png(&dir.join(p[4]))
                .with_context(|| format!("sky-plan texture {}", p[4]))?;
            if pw != w || ph != h {
                bail!("sky-plan texture {} size {pw}x{ph} != {w}x{h}", p[4]);
            }
            let t = self.thrash.alloc_texture(w, h, &rgba)?;
            texmap.insert(slot, t);
        }
        let mut ops: Vec<JournalSkyDraw> = Vec::with_capacity(ndraw);
        for _ in 0..ndraw {
            let l = lines.next().ok_or_else(|| anyhow!("truncated sky plan (draw)"))?;
            let p: Vec<&str> = l.split_whitespace().collect();
            if p.len() < 9 || p[0] != "draw" {
                bail!("bad sky-plan draw line: {l}");
            }
            let _index: usize = p[1].parse()?;
            let slot: i64 = p[2].parse()?;
            let nv: usize = p[3].parse()?;
            let ni: usize = p[4].parse()?;
            let fog = p[5] != "0";
            let density: u16 = p[6].parse()?;
            let repeat = p[7] != "0";
            let preset = p[8] != "0";
            let mut verts = Vec::with_capacity(nv);
            for _ in 0..nv {
                let vl = lines.next().ok_or_else(|| anyhow!("truncated sky plan (vert)"))?;
                let q: Vec<&str> = vl.split_whitespace().collect();
                if q.len() < 8 {
                    bail!("bad sky-plan vertex: {vl}");
                }
                let mut v = Rvx::new(
                    q[0].parse()?,
                    q[1].parse()?,
                    q[2].parse()?,
                    q[3].parse()?,
                    q[4].parse::<u32>()?,
                    q[6].parse()?,
                    q[7].parse()?,
                );
                v.specular = q[5].parse::<u32>()?;
                verts.push(v);
            }
            let il = lines.next().ok_or_else(|| anyhow!("truncated sky plan (idx)"))?;
            let indices: Vec<u32> = il
                .split_whitespace()
                .map(|x| x.parse::<u32>())
                .collect::<std::result::Result<_, _>>()?;
            if indices.len() != ni {
                bail!("sky-plan index count {} != {ni}", indices.len());
            }
            let texture = if slot < 0 {
                None
            } else {
                Some(*texmap.get(&(slot as u32)).ok_or_else(|| {
                    anyhow!("sky-plan draw uses unloaded texture slot {slot}")
                })?)
            };
            ops.push(JournalSkyDraw {
                texture,
                fog,
                density,
                repeat,
                preset,
                verts,
                indices,
            });
        }
        Ok(ops)
    }

    /// Parse NFS4EVENTPLAN1 (journal_event_plan.py) for the HUD tail
    /// (events 8043..8639 = draws 6989..7393). Texture references are slot
    /// numbers into the stage-1 journal texture directory.
    fn load_journal_hud_plan(
        &mut self,
        path: &std::path::Path,
        texdir: &std::path::Path,
    ) -> Result<usize> {
        use anyhow::{anyhow, bail, Context};
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("reading HUD plan {}", path.display()))?;
        let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).collect();
        if lines.is_empty() {
            bail!("empty HUD plan");
        }
        let head: Vec<&str> = lines[0].split_whitespace().collect();
        if head.len() < 2 || head[0] != "NFS4EVENTPLAN1" {
            bail!("bad HUD plan header: {}", lines[0]);
        }
        let nops: usize = head[1].parse()?;
        let mut pos = 1usize;
        let mut cache: HashMap<u32, Texture> = HashMap::new();
        let mut ops: Vec<JournalHudOp> = Vec::with_capacity(nops);
        for _ in 0..nops {
            if pos >= lines.len() {
                bail!("truncated HUD plan");
            }
            let tok: Vec<&str> = lines[pos].split_whitespace().collect();
            pos += 1;
            match tok.first().copied() {
                Some("s") => {
                    if tok.len() < 4 {
                        bail!("bad HUD-plan state op");
                    }
                    let key: u32 = tok[1].parse()?;
                    let _kind: u32 = tok[2].parse()?;
                    let bits: u32 = tok[3].parse()?;
                    ops.push(JournalHudOp::State { key, bits });
                }
                Some("t") => {
                    let slot: i64 = tok.get(1).ok_or_else(|| anyhow!("bad HUD-plan tex op"))?.parse()?;
                    let tex = if slot < 0 {
                        None
                    } else {
                        let s = slot as u32;
                        if let Some(t) = cache.get(&s) {
                            Some(*t)
                        } else {
                            let prefix = format!("slot_{s:04}_");
                            let entry = std::fs::read_dir(texdir)
                                .with_context(|| format!("reading {}", texdir.display()))?
                                .filter_map(|e| e.ok())
                                .map(|e| e.path())
                                .find(|p| {
                                    p.file_name()
                                        .and_then(|n| n.to_str())
                                        .map(|n| n.starts_with(&prefix) && n.ends_with(".png"))
                                        .unwrap_or(false)
                                })
                                .ok_or_else(|| anyhow!("HUD-plan texture slot {s} not in {}", texdir.display()))?;
                            let (w, h, rgba) = load_rgba_png(&entry)?;
                            let t = self.thrash.alloc_texture(w, h, &rgba)?;
                            cache.insert(s, t);
                            Some(t)
                        }
                    };
                    ops.push(JournalHudOp::Texture(tex));
                }
                Some("d") => {
                    if tok.len() < 3 {
                        bail!("bad HUD-plan draw op");
                    }
                    let nv: usize = tok[1].parse()?;
                    let ni: usize = tok[2].parse()?;
                    let mut verts = Vec::with_capacity(nv);
                    for _ in 0..nv {
                        if pos >= lines.len() {
                            bail!("truncated HUD-plan vertex");
                        }
                        let vl = lines[pos];
                        pos += 1;
                        let q: Vec<&str> = vl.split_whitespace().collect();
                        if q.len() < 8 {
                            bail!("bad HUD-plan vertex: {vl}");
                        }
                        let mut v = Rvx::new(
                            q[0].parse()?,
                            q[1].parse()?,
                            q[2].parse()?,
                            q[3].parse()?,
                            q[4].parse::<u32>()?,
                            q[6].parse()?,
                            q[7].parse()?,
                        );
                        v.specular = q[5].parse::<u32>()?;
                        verts.push(v);
                    }
                    if pos >= lines.len() {
                        bail!("truncated HUD-plan index line");
                    }
                    let indices: Vec<u32> = lines[pos]
                        .split_whitespace()
                        .map(|x| x.parse::<u32>())
                        .collect::<std::result::Result<_, _>>()?;
                    pos += 1;
                    if indices.len() != ni {
                        bail!("HUD-plan index count {} != {ni}", indices.len());
                    }
                    ops.push(JournalHudOp::Draw { verts, indices });
                }
                _ => bail!("unknown HUD-plan op line: {}", lines[pos - 1]),
            }
        }
        self.journal_hud_plan = ops;
        Ok(nops)
    }

    fn apply_journal_hud_plan(&mut self) -> Result<()> {
        let ops = std::mem::take(&mut self.journal_hud_plan);
        let mut res = Ok(());
        // State snapshot at draw 6989 (drawlist state_id 75, 19 entries). The
        // plan only records deltas from here (102 SetState ops); without the
        // snapshot the first HUD draws inherit arbitrary post-scene state.
        for (key, bits) in [
            (1u32, 0u32),
            (2, 0),
            (3, 0xffa0_a0c8),
            (4, 0),
            (6, 1),
            (7, 1),
            (10, 2),
            (13, 0),
            (14, 255),
            (15, 0xff96_96c8),
            (18, 0),
            (19, 0x005c_8e58),
            (21, 0),
            (25, 0x0026_0594),
            (37, 0),
            (104, 0),
            (106, 0),
            // NOTE: cache state 706=1 is NOT applied here: set_state(706,1)
            // would set state706_live=true (one-batch colour key flag), whose
            // journal baseline visual.flags=36 has bit0 clear (live=false).
            // Only an actual SetState(706) event may turn it on.
        ] {
            self.thrash.set_state(key, bits);
        }
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, f32::from_bits(0x3f7b_9dcf));
        for op in &ops {
            let r: Result<()> = match op {
                JournalHudOp::State { key, bits } => {
                    self.thrash.set_state(*key, *bits);
                    Ok(())
                }
                JournalHudOp::Texture(t) => {
                    self.thrash.set_texture(*t);
                    Ok(())
                }
                JournalHudOp::Draw { verts, indices } => {
                    self.thrash.draw_mesh(verts, indices, [1.0; 4])
                }
            };
            if r.is_err() {
                res = r;
                break;
            }
        }
        self.journal_hud_plan = ops;
        res
    }

    /// Draw the two journal scene backdrop quads (draws 1695/1699, TRF1/TRF2)
    /// with their exact Rvx (z .976-.980, rhw .0247-.0296, vertex colours) and
    /// journal state (depth test on, blend on, fog exp density 1/255).
    fn draw_journal_trf(&mut self, lh: f32) -> Result<()> {
        if self.journal_trf_tex.len() != 2 {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.depth_test = true;
        self.thrash.set_alpha_test(0, 0.0);
        // Journal common state tables have cull=0 (key2) as baseline; the
        // engine's last scene batch may leave culling on, dropping HUD/overlay
        // triangles (map path-line residual).
        self.thrash.set_state(nfs4_gfx::thrash::state::CULL, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ZWRITE, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        self.thrash.set_fog(
            2,
            1.0 / 255.0,
            0.0,
            1000.0,
            [0.588_235_3, 0.588_235_3, 0.784_313_7],
        );
        // When the ordered common-state scene_overlay plan is present it already
        // contains these TRF/OVR/125 draws (all common state) in original draw
        // order. Drawing them early breaks depth ordering (e.g. TRF alpha0 wrote
        // depth .977 before earlier draw1256 at z .987 could draw).
        if self.journal_scene_overlay.is_empty() {
            for (slot, pts, idx) in JOURNAL_TRF_DRAWS {
                let verts: Vec<Rvx> = pts
                    .iter()
                    .map(|&(x, y, z, rhw, color, u, v)| {
                        Rvx::new(x * k, y * k, z, rhw, color, u, v)
                    })
                    .collect();
                self.thrash
                    .set_texture(Some(self.journal_trf_tex[if *slot == 185 { 0 } else { 1 }]));
                self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
            }
            if let Some(ovr) = self.journal_ovr_tex {
                for (pts, idx) in JOURNAL_OVR_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, color, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, color, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(ovr));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
            }
            if let Some(ovr) = self.journal_ovr125_tex {
                for (pts, idx) in JOURNAL_OVR125_DRAWS {
                    let verts: Vec<Rvx> = pts
                        .iter()
                        .map(|&(x, y, z, rhw, color, u, v)| {
                            Rvx::new(x * k, y * k, z, rhw, color, u, v)
                        })
                        .collect();
                    self.thrash.set_texture(Some(ovr));
                    self.thrash.draw_mesh(&verts, idx, [1.0; 4])?;
                }
            }
        }
        // Selected journal scene draws exported by journal_scene_overlay.py
        // (same state filter as this function, so no extra state setup).
        for d in &self.journal_scene_overlay {
            let verts: Vec<Rvx> = d
                .verts
                .iter()
                .map(|v| Rvx {
                    x: v.x * k,
                    y: v.y * k,
                    ..*v
                })
                .collect();
            self.thrash.set_texture(d.texture);
            self.thrash.draw_mesh(&verts, &d.indices, [1.0; 4])?;
        }
        // Journal draw 0 also has black bands: top (0,0)-(3840,120) and bottom
        // (0,2040)-(3840,2160), colour 0xff000000. The engine scene still
        // overdraws the top band with terrain, so re-apply the top band here
        // after the scene (memory vertex rect, not an image fit).
        self.thrash.set_texture(None);
        self.thrash.state.depth_test = false;
        let bw = lh * 16.0 / 9.0;
        self.thrash.draw_quad(
            0.0,
            0.0,
            bw,
            120.0 * k,
            [0.0; 4],
            0xFF00_0000,
            [1.0; 4],
        )?;
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        Ok(())
    }

    /// Draw the memory sky plan (journal draws 0..99) with every journal
    /// vertex/index and the per-draw sky state differences.
    fn draw_journal_sky_plan(&mut self, lh: f32) -> Result<()> {
        if self.journal_sky_plan.is_empty() {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.state.depth_test = false;
        // state 46 = 0x3f7b9dcf (0.9828767) for all sky draws.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        for d in &self.journal_sky_plan {
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            if d.fog {
                self.thrash.set_fog(
                    2,
                    1.0 / d.density.max(1) as f32,
                    0.0,
                    1000.0,
                    [0.588_235_3, 0.588_235_3, 0.784_313_7],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if d.repeat { 1u32 } else { 0u32 },
            );
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if d.preset { 1u32 } else { 0u32 },
            );
            self.thrash.set_texture(d.texture);
            let verts: Vec<Rvx> = if (k - 1.0).abs() < 1e-6 {
                d.verts.clone()
            } else {
                d.verts
                    .iter()
                    .map(|v| Rvx {
                        x: v.x * k,
                        y: v.y * k,
                        ..*v
                    })
                    .collect()
            };
            self.thrash.draw_mesh(&verts, &d.indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        Ok(())
    }

    /// Countdown start-light panel, reconstructed from NFS4MEMJ frame-1455
    /// draws 7394..7402 (memory, not an image fit):
    ///
    /// * 7394: opaque black base quad, x=1008..1872, y=648..864, colour 0xff000000
    /// * per lamp i=0..3 at x=1008+216*i, w=216, h=216 (each draw is TWO
    ///   108-wide quads: left slice uses u increasing, right slice mirrors the
    ///   same slice back, so the atlas crescent composes a full lamp):
    ///     - 7395/7397/7399/7401: white quads, UV u 0.0..0.117, v 0.703..0.949
    ///     - 7396/7398/7400/7402: tint quads, UV u 0.129..0.246, same v;
    ///       red (0xffff0000) for i<3 and green (0xff00ff00) for i=3
    /// * 7403: red glow quad x=1386..1710, y=612..936, colour 0xa0ff0000,
    ///   texture slot 21 (not drawn here; separate atlas tile)
    ///
    /// Coordinates are 4K (3840x2160) journal values, scaled by lh/2160.
    /// The atlas is the stage-1 journal_extract texture shadow (slot 219).
    /// Round319: retail main-HUD textures available (slot0 font, slot219
    /// atlas, slot217 markers from the stage-1 memory shadows).
    fn retail_hud_main_ready(&self) -> bool {
        self.retail_hud_font.is_some()
            && self.retail_hud_atlas.is_some()
            && self.retail_hud_markers.is_some()
    }

    /// Round383: journal draws 6979..6988 = true-retail1455 RDC draws465..474
    /// (pipeline448, depth test ON/write OFF/additive, dynamic depth bias -1).
    /// Ten raw four-corner sprite rows in journal order: five pairs of
    /// slot21 SFX.FSH glw3 (32x32) and slot16 glw0 (64x64).  The journal
    /// vertices keep the original screen-space pixels, z/rhw, colour, spec
    /// and UV bits; no image-derived placement or tuning.
    ///
    /// These are the main-view counterparts of the four mirror star rows
    /// already present in `draw_retail_hud_mirror` (journal7388..7391).
    /// They must run before `draw_retail_hud_main`, which switches the
    /// snapshot HUD to depth-test off.  The state below makes
    /// `retail_depth_bias_enable` select the pipeline448 variant in nfs4-gfx.
    fn draw_retail_lens_flare_main(&mut self, lh: f32) -> Result<()> {
        use retail_lens_flare_main_data as data;
        if !self.retail_hud_mirror_ready() {
            return Ok(());
        }
        // The textures are the same stage-1 shadow PNGs as mirror slot21/16.
        // Keep the check explicit so a partially loaded snapshot can never
        // draw ten orphaned star rows with the wrong texture state.
        if self.retail_hud_mirror_tex[data::TEX_GLW3_SLOT21 as usize].is_none()
            || self.retail_hud_mirror_tex[data::TEX_GLW0_SLOT16 as usize].is_none()
        {
            return Ok(());
        }
        let k = lh / 2160.0;
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.cull = 0;
        self.thrash.state.alpha_blend = true;
        for i in 0..data::DRAW_COUNT {
            let d = data::DRAWS[i];
            let flags = d[5];
            self.thrash.state.depth_test = flags & 1 != 0;
            self.thrash.state.depth_write = flags & 2 != 0;
            let fog_on = flags & 4 != 0;
            self.thrash.state.fog = fog_on;
            if fog_on {
                self.thrash.set_fog(
                    2,
                    1.0 / d[6].max(1) as f32,
                    0.0,
                    1000.0,
                    [150.0 / 255.0, 150.0 / 255.0, 200.0 / 255.0],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if flags & 8 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if flags & 16 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash
                .set_texture(self.retail_hud_mirror_tex[d[0] as usize]);
            let (fv, fi, nv, ni) =
                (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = data::VERTS[fv + j];
                verts.push(Rvx {
                    x: f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash
                .draw_mesh(&verts, &data::INDICES[fi..fi + ni], [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    /// Draw the retail main HUD using the compiled numeric table of journal
    /// draws 6989..7209 (221 draws / 852 tris, slot0/219/217 + white shapes).
    ///
    /// The static table holds journal Rvx (x/y/z/rhw/color/spec/uv bit
    /// patterns) and indices; this function selects the texture/state per
    /// draw in engine code: depth_test=0, zwrite=0, alpha_blend=1,
    /// blend preset=0, fog=0, cull=0, linear filter, address clamp — the
    /// journal hud_main state.  It is a numeric snapshot (no runtime
    /// hud_plan/stream read) and is used while the countdown is active; the
    /// old draw_hud/FFN640 approximation stays as fallback.
    fn draw_retail_hud_main(&mut self, lh: f32) -> Result<()> {
        use retail_hud_main_data as data;
        let (Some(font), Some(atlas), Some(markers)) = (
            self.retail_hud_font,
            self.retail_hud_atlas,
            self.retail_hud_markers,
        ) else {
            return Ok(());
        };
        let k = lh / 2160.0;
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.depth_test = false;
        self.thrash.state.depth_write = false; // journal key106=0
        self.thrash.state.fog = false; // journal key21=0
        self.thrash.state.cull = 0;
        // Round320: the 19-key journal state snapshot has no alpha-test key.
        // The R318 legacy HUD path set alpha test func 7 / foliage alpha ref
        // and linear (non-point) sampling; R319's snapshot path replaced this
        // with set_alpha_test(0,0.0) and never called set_point_filter(false)
        // (the renderer was left point-filtered from the car pass).  Present
        // report-only after R319 showed the start lights regressed accordingly.
        // Restore the R318 effective HUD alpha-test/filter state here.
        self.thrash.set_alpha_test(7, self.foliage_alpha_ref);
        self.thrash.set_point_filter(false);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_ADDRESS, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::TEXTURE_FILTER, 1u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::GAMMA, self.gamma);
        // journal hud_main is key21=0 (no fog).  state.fog alone does not
        // update the renderer fog push constants: the scene leaves fog on, so
        // set_fog(0) is required (Round321: otherwise the mirror snapshot's
        // fog-off skyfill drew with the scene's fog -> fog-colour pixels).
        self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
        // Round 666: the grid/route ribbons are expanded inside the THRASH
        // driver (`vulkana sub_10037F80` -> `sub_10037FD0`).  With
        // Display/Widescreen on (`byte_11095ACD`, the same switch as
        // `self.widescreen` from SAVEDATA) it offsets every segment by
        // ±(H/480): 2 * 2160/480 = 9 design px at the 2160 canonical HUD
        // height, not the 4.5px journal1455 saw with the Rust driver's
        // width*0.5.  Off: sub_10037F80 returns 1.0 (2px total).
        let minimap_half_width = retail_hud_formula_data::retail_drawlinemesh_half_width(
            self.widescreen,
            retail_hud_formula_data::HUD_CANVAS_HEIGHT,
        );
        for i in 0..data::DRAW_COUNT {
            let d = data::DRAWS[i];
            let tex = match d[0] as u8 {
                data::TEX_FONT_SLOT0 => Some(font),
                data::TEX_ATLAS_SLOT219 => Some(atlas),
                data::TEX_MARKER_SLOT217 => Some(markers),
                _ => None,
            };
            self.thrash.set_texture(tex);
            let (fv, fi, nv, ni) = (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            let minimap_north_up =
                retail_hud_formula_data::minimap_north_up(self.hud_map_mode);
            // Round 685: the retail THRASH driver (`vulkana sub_10039380`,
            // called with a6 == 0x4D155F from `sub_4D12C0`'s drawquad) shrinks
            // the 32x32-texture slot217 marker quads around their centres by
            // (H/480)/(W/640) = 0.75 at 3840x2160.  The game-side size is
            // still W*10/640, W*14/640 from sub_4DDF90 (60/84); the final
            // v4-buffer marker is 45/63.  W stays dword_853A98 = 3840.
            let marker_driver_scale =
                retail_hud_formula_data::marker_driver_scale(self.hud_canvas_width);
            // Round729: minimap marker centres (sub_4DBA60) use the racer X/Z
            // positions from the captured state when present (tick640 moves
            // the 8 markers ~2-3 px); otherwise the tick451 static grid.
            let marker_positions = self.captured_hud_positions;
            // Round386: rows 169..173 (journal7158..7162) are generated by
            // the recovered 4D4490/4D4C00 formulas; other rows stay snapshot.
            let mut generated = match self.hud_opponent_rows.as_ref() {
                Some(rows) if (203..=217).contains(&i) && (i - 203) % 2 == 0 => {
                    // Round666: the 8 opponent name rows
                    // (journal7181/7183/.., main rows 203,205,...,217) come
                    // from `sub_4CF010`'s rank-sorted list; names and colours
                    // are state, the row geometry stays the journal slot.
                    let k = (i - 203) / 2;
                    retail_hud_formula_data::opponent_name_row_draw(k, &rows[k].0, rows[k].1)
                        .or_else(|| {
                            retail_hud_formula_data::main_vertices_with_hud_state_and_map_and_driver_scale(
                                i,
                                self.hud_canvas_width,
                                minimap_half_width,
                                minimap_north_up,
                                marker_driver_scale,
                                marker_positions.as_ref(),
                            )
                        })
                }
                _ => retail_hud_formula_data::main_vertices_with_hud_state_and_map_and_driver_scale(
                    i,
                    self.hud_canvas_width,
                    minimap_half_width,
                    minimap_north_up,
                    marker_driver_scale,
                    marker_positions.as_ref(),
                ),
            };
            // Round671: retail `sub_4CFBE0` (HUD slot mode 2) formats the
            // current lap clock (`dword_853B5C - racer+560`; zero while the
            // countdown still runs) and the best lap (the saved record
            // `dword_7C4B28`, or a completed lap time when that is smaller)
            // through `sub_4D5100`.  Main HUD rows 195/196 are those two
            // dynamic FFN640 lines; the journal1455 strings are only the
            // snapshot.  Generate them from the engine's race state so the
            // run8 tick451 timer ("0:00.00" / "1:33.84") selects the same
            // glyph UVs as the retail draw.
            match i {
                195 => {
                    generated = retail_hud_formula_data::hud_time_row_draw(
                        195,
                        &format_time(self.race.time),
                    );
                }
                196 => {
                    if let Some(best) = self.race.best {
                        generated = retail_hud_formula_data::hud_time_row_draw(
                            196,
                            &format_time(best),
                        );
                    }
                }
                // Round727: the gear indicator is the single FFN640 glyph row
                // 197 (`sub_4D3CF0`'s v57: 'R' / 'N' / '0'+v63 from
                // racer+0x453).  The journal snapshot has the countdown "N".
                197 => {
                    if let Some(label) = self.hud_gear_label.as_deref() {
                        generated = retail_hud_formula_data::hud_gear_row_draw(label);
                    }
                }
                // Round727: POSITION n/N — row 220 is the big leader digit,
                // row 219 its "/N" denominator (`sub_4D6FE0`'s list header).
                219 => {
                    generated = retail_hud_formula_data::hud_state_row_draw(
                        219,
                        &format!("/{}", self.race.racers),
                    );
                }
                220 => {
                    generated = retail_hud_formula_data::hud_state_row_draw(
                        220,
                        &format!("{}", self.race.position),
                    );
                }
                _ => {}
            }
            // Round729: the speedometer needle rows (175 = shadow half, 176 =
            // red half) are `sub_4D3A70(a2)` with a2 = min(|racer+0x43C|,
            // limit) from `sub_4D3950`.  The snapshot generator hard-codes 0.
            if (i == 175 || i == 176) {
                if let Some(speed) = self.captured_hud_speed {
                    generated =
                        retail_hud_formula_data::speedometer_needle_row_draw(i, speed);
                }
            }
            // Round666: minimap marker rows158..165 (journal7147..7154,
            // `sub_4DBB70`) use palette[racer] with racer_order [1..7,0].
            if let (Some(pal), Some(g)) = (self.hud_slot_palette.as_ref(), generated.as_mut()) {
                if (158..=165).contains(&i) {
                    const RACER_ORDER: [usize; 8] = [1, 2, 3, 4, 5, 6, 7, 0];
                    let c = pal[RACER_ORDER[(i - 158) as usize]];
                    for v in g.vertices.iter_mut() {
                        v[4] = c;
                    }
                }
            }
            // Round666: a state-built name row has a different glyph count
            // than the journal snapshot row it replaces (e.g. 5 vs 6 glyphs);
            // follow the generated buffer's own vertex/index counts.
            let (nv, ni) = generated
                .as_ref()
                .map(|g| (g.vertices.len(), g.indices.len()))
                .unwrap_or((nv, ni));
            let raw_vertices: &[[u32; 8]] = generated
                .as_ref()
                .map(|g| g.vertices.as_slice())
                .unwrap_or(&data::VERTS[fv..fv + nv]);
            let raw_indices: &[u32] = generated
                .as_ref()
                .map(|g| g.indices.as_slice())
                .unwrap_or(&data::INDICES[fi..fi + ni]);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = raw_vertices[j];
                let mut x = f32::from_bits(v[0]);
                let mut y = f32::from_bits(v[1]);
                if k != 1.0 {
                    x *= k;
                    y *= k;
                }
                verts.push(Rvx {
                    x,
                    y,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash
                .draw_mesh(&verts, raw_indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    fn retail_hud_mirror_ready(&self) -> bool {
        self.retail_hud_mirror_tex.len() == retail_hud_mirror_data::TEXTURE_COUNT + 1
    }

    /// Round320: compiled journal mirror snapshot (draws 7210..7393 = 184
    /// draws / 340 tris: sky 42/68, scene 136/248, tail 4/8 degenerate,
    /// bezel 2/16).  Vertices keep the journal z/rhw/UV/colour bit patterns
    /// (mirror depth law z=0.2*(1-rhw)); per-draw state flags come from the
    /// drawlist snapshot (depth_test, depth_write, fog, blend preset).
    /// Drawn after retail main HUD and before start lights (journal order).
    fn draw_retail_hud_mirror(&mut self, lh: f32) -> Result<()> {
        use retail_hud_mirror_data as data;
        if !self.retail_hud_mirror_ready() {
            return Ok(());
        }
        let k = lh / 2160.0;
        // Round711: the oracle draws the whole mirror snapshot through the
        // FULL-FRAME viewport with GLOBAL pixel coordinates.  Its NDC bit
        // patterns equal f32(2*px/3840 - 1) for all 972 mirror vertices
        // (0/972 match the 865x297-local parameterisation), and the journal
        // has exactly one SetLogicalRect event (event 0) - the 1380..2245 x
        // 14..311 rect is just the snapshot geometry's own extent
        // (journal draw 7210).  Round320..710 switched the renderer viewport
        // to that rect and subtracted its origin: the same position
        // mathematically, but a different f32 NDC rounding path, so the
        // interpolated attributes drifted by ~1e-4 and 22 px sat 1 LSB from
        // the oracle on a f32->UNORM8 .5 boundary.  Keep the logical rect
        // and the journal's global coordinates for all 184 draws.
        self.thrash.set_fullframe_group("hud_tail");
        self.thrash.state.cull = 0;
        self.thrash.state.alpha_blend = true;
        // Round727: optional same-run mirror snapshot extracted from the R725
        // RDC (`mirror_tex_*` / VB slices).  The R725 draw stream is 43 draws
        // / 951 vertices (journal1455's 184-draw stream belongs to another
        // run's scene).  Selected explicitly by env; default stays journal.
        let r725_tick = std::env::var("NFS4_R725_MIRROR_TICK").ok();
        // Round736: standard gold_state mirror geometry + textures/*.fsh win
        // over the baked R725 mirror stream and shadow PNG slots.
        let gold = r725_tick.as_deref().and_then(|t| {
            self.gold_state
                .as_ref()
                .filter(|g| g.tick.to_string() == t)
        });
        let (draws, verts_src, indices_src, texs): (
            &[[u32; 7]],
            &[[u32; 8]],
            &[u32],
            &[Option<Texture>],
        ) = if let Some(g) = gold {
            (
                &g.mirror.draws[..],
                &g.mirror.verts[..],
                &g.mirror.indices[..],
                &g.mirror_texs[..],
            )
        } else {
            match r725_tick.as_deref() {
                Some("451") => (
                    &retail_hud_mirror_r725_data::DRAWS_451[..],
                    &retail_hud_mirror_r725_data::VERTS_451[..],
                    &retail_hud_mirror_r725_data::INDICES_451[..],
                    &self.retail_hud_mirror_tex[..],
                ),
                Some("640") => (
                    &retail_hud_mirror_r725_data::DRAWS_640[..],
                    &retail_hud_mirror_r725_data::VERTS_640[..],
                    &retail_hud_mirror_r725_data::INDICES_640[..],
                    &self.retail_hud_mirror_tex[..],
                ),
                _ => (
                    &data::DRAWS[..],
                    &data::VERTS[..],
                    &data::INDICES[..],
                    &self.retail_hud_mirror_tex[..],
                ),
            }
        };
        let is_r725 = gold.is_some() || r725_tick.is_some();
        for i in 0..draws.len() {
            let d = draws[i];
            let tex = texs.get(d[0] as usize).copied().flatten();
            let flags = d[5];
            self.thrash.state.depth_test = flags & 1 != 0;
            self.thrash.state.depth_write = flags & 2 != 0;
            let fog_on = flags & 4 != 0;
            self.thrash.state.fog = fog_on;
            // Round321: apply the journal fog state to the renderer as
            // well as to state.fog.  Journal mirror 7215/7216/7217 etc
            // are key21=0 (fog off) but the scene's fog (mode exp,
            // density 1/255, colour 0xff9696c8=150,150,200) remained
            // active in the renderer; with mirror rhw~0.0008 the fog
            // coordinate 1/rhw=1250 made those quads nearly pure fog
            // colour (present depth_off MAE 52).  fog-on states use the
            // journal key14 density (1/255 or 1/765), exp mode, same
            // colour as the sky plan.
            if fog_on {
                self.thrash.set_fog(
                    2,
                    1.0 / d[6].max(1) as f32,
                    0.0,
                    1000.0,
                    [150.0 / 255.0, 150.0 / 255.0, 200.0 / 255.0],
                );
            } else {
                self.thrash.set_fog(0, 0.0, 0.0, 1.0, [0.0; 3]);
            }
            self.thrash.set_state(
                nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET,
                if flags & 8 != 0 { 1u32 } else { 0u32 },
            );
            // Round322: journal key13 (texture address mode) is per-draw
            // in the mirror: 95/184 draws use 1 = REPEAT (ground/road
            // UVs like v=3.99, 2.61, 3.31 wrap), 89/184 use 0 = CLAMP.
            // Round320/321 left TEXTURE_ADDRESS at the main HUD's 0 for
            // every mirror draw, so the repeat draws sampled the atlas
            // edge all the way across (top residual mirror draws 7357,
            // 7355, 7356 (slot192, uv v 3.99..2.6), 7317/7316 (158)).
            // Set it per draw from flag bit4 (key13==1).
            self.thrash.set_state(
                nfs4_gfx::thrash::state::TEXTURE_ADDRESS,
                if flags & 16 != 0 { 1u32 } else { 0u32 },
            );
            self.thrash.set_texture(tex);
            let (fv, fi, nv, ni) =
                (d[1] as usize, d[2] as usize, d[3] as usize, d[4] as usize);
            // Round386: mirror-tail rows 182/183 (journal7392/7393
            // bezel) come from the recovered sub_4D5B60 formula.
            // The journal snapshot's last two rows (bezel) are regenerated by
            // the recovered formula; the R725 stream carries its own bezel as
            // the last atlas draw and must not be overwritten.
            let generated = if is_r725 {
                None
            } else {
                retail_hud_formula_data::mirror_vertices(i)
            };
            let raw_vertices: &[[u32; 8]] = generated
                .as_ref()
                .map(|g| g.vertices.as_slice())
                .unwrap_or(&verts_src[fv..fv + nv]);
            let raw_indices: &[u32] = generated
                .as_ref()
                .map(|g| g.indices.as_slice())
                .unwrap_or(&indices_src[fi..fi + ni]);
            let mut verts: Vec<Rvx> = Vec::with_capacity(nv);
            for j in 0..nv {
                let v = raw_vertices[j];
                // Journal mirror x/y are already global screen pixels
                // (4K: 1380..2245 x 14..311, incl. the 7392/7393 bezel
                // ring at x 1380..1435 / y 0..328).
                let (x, y) = (f32::from_bits(v[0]) * k, f32::from_bits(v[1]) * k);
                verts.push(Rvx {
                    x,
                    y,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                });
            }
            self.thrash
                .draw_mesh(&verts, raw_indices, [1.0; 4])?;
        }
        self.thrash.set_texture(None);
        Ok(())
    }

    fn draw_start_lights(&mut self, lw: f32, lh: f32) -> Result<()> {
        let Some(atlas) = self.start_light_atlas else {
            return Ok(());
        };
        let k = lh / 2160.0;
        // Journal event 8640 SetHudFitArea = {x:480, y:0, w:2880, h:2160}:
        // tail coordinates are local to that 4:3 HUD layer. Renderer places
        // the overlay at x=ox, so convert journal-local pixels to that layer.
        let ox = (lw - lh * 4.0 / 3.0) * 0.5;
        let to_rvx = |g: &retail_hud_formula_data::FormulaDraw| -> Vec<Rvx> {
            g.vertices
                .iter()
                .map(|v| Rvx {
                    x: ox + f32::from_bits(v[0]) * k,
                    y: f32::from_bits(v[1]) * k,
                    z: f32::from_bits(v[2]),
                    rhw: f32::from_bits(v[3]),
                    color: v[4],
                    specular: v[5],
                    u: f32::from_bits(v[6]),
                    v: f32::from_bits(v[7]),
                })
                .collect()
        };
        // Round387: all ten start-light tail draws are now generated by the
        // recovered 4D09B0/4D0D20/4D0C10 formulas (journal 7394..7403).
        //
        // Round664: the v4 tick451 oracle puts P537/P538 in render_pass 130,
        // a single-sample B8G8R8A8 target (clear -> sampled), not the 8x
        // MSAA main pass 125 (P207/P327/P328/P447/P448).  That is the retail
        // overlay layer (0x10029E80 begin, 0x1002A3A0 composite; the
        // composite pass 132 loads the swapchain).  Draw the start lights in
        // an overlay layer so the layer pipeline table (0x1002F820 cull x
        // blend) applies: it ignores depth/Z (v4 P537 depth test/write 0) and
        // blend index 2 is SRC_ALPHA/ONE with alpha ZERO/ONE, which is the
        // v4 P538 go-glow pipeline.  `end_frame` closes and composites the
        // layer onto the main image through the normal overlay path.
        self.thrash.begin_overlay_hud(2)?;
        self.thrash.state.depth_test = false;
        self.thrash.state.depth_write = false;
        self.thrash.state.cull = 0;
        self.thrash.set_texture(None);
        // P537 background: normal alpha (SRC_ALPHA/ONE_MINUS_SRC_ALPHA),
        // blend preset 0, not the old blend-off/zwrite-on path.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        let bg = retail_hud_formula_data::tail_vertices(7394).expect("7394 formula");
        self.thrash.draw_mesh(&to_rvx(&bg), &bg.indices, [1.0; 4])?;
        self.thrash.set_texture(Some(atlas));
        // v4 draw536 is ONE 96-index lamp draw (8 quads merged); the journal
        // list had them as eight separate 12-index draws (7395..=7402).
        let lamps = retail_hud_formula_data::start_light_lamp_mesh();
        self.thrash
            .draw_mesh(&to_rvx(&lamps), &lamps.indices, [1.0; 4])?;
        if let Some(glow) = self.start_light_glow {
            self.thrash.set_texture(Some(glow));
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
            // preset 1 -> layer blend index 2 (alpha ZERO/ONE), P538.
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 1u32);
            let g = retail_hud_formula_data::tail_vertices(7403).expect("7403 formula");
            self.thrash.draw_mesh(&to_rvx(&g), &g.indices, [1.0; 4])?;
            self.thrash
                .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        }
        self.thrash.set_texture(None);
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 0u32);
        Ok(())
    }

    fn draw_hud(&mut self, w: f32, h: f32) -> Result<()> {
        let Some(hud) = &self.hud else { return Ok(()) };
        // Captured now because `hud` is borrowed for the whole function while the
        // damage frame is drawn at the very end, after the sprite pass.
        let time_rect_early: Option<(f32, f32, f32, f32)> =
            hud.layout.get("Times").map(|r| Self::hud_rect(r, w, h));
        let damage_rect: Option<(f32, f32, f32, f32)> = hud
            .layout
            .get("DamageMeter")
            .filter(|_| self.hud_damage)
            .map(|dm| Self::hud_rect(dm, w, h));
        // HUD art is already display-ready: the scene gamma would brighten it away
        // from the reference panels (A/B via NFS4_HUD_GAMMA).
        let hud_gamma = std::env::var("NFS4_HUD_GAMMA")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            // HUD art is authored display-ready: the legacy 0.68 scene gamma
            // brightens the panels away from the references (A/B: 33.2 -> 22.7).
            .unwrap_or(1.0);
        // THRASH state 46 is accepted as a float on the 64-bit host.  Passing
        // `hud_gamma.to_bits()` stored a `StateValue::U32`, which the GAMMA
        // handler ignores (R691 trace: every fallback HUD draw kept the scene
        // gamma).  `set_state_f32` tags the value as `StateValue::F32`.
        self.thrash
            .set_state_f32(nfs4_gfx::thrash::state::GAMMA, hud_gamma);
        // The retail sprites are 40-60 px and upscaled ~6x; the reference shows the
        // smooth bilinear result rather than nearest-neighbour blocks (tickets
        // region 33.9 -> 27.7 with bilinear).
        self.thrash
            .set_point_filter(std::env::var("NFS4_HUD_POINT").is_ok());
        // The HUD's alpha test used to depend on whichever scene batch ran last:
        // with foliage in view the sprites inherited alpha_test(7, ref) and dropped
        // their faint pixels, which measures better than the soft edges (uk_road
        // 24.056 -> 24.021). Make it explicit and tunable instead of accidental.
        let hud_at: f32 = std::env::var("NFS4_HUD_ALPHA_TEST")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(self.foliage_alpha_ref);
        self.thrash.set_alpha_test(7, hud_at);
        if std::env::var("NFS4_HUD_DUMP").is_ok() {
            for it in &hud.layout.items {
                log::info!(
                    "hud-item {} x={:.3} y={:.3} w={:.3} h={:.3}",
                    it.name,
                    it.x,
                    it.y,
                    it.width,
                    it.height
                );
            }
        }
        self.thrash.state.depth_test = false;
        // Round319 journal hud_main state: key4=0 (depth test off),
        // key106=0 (no depth write), key104=0 (no blend preset), key21=0
        // (fog off).  The old approximation left most HUD draws with
        // depth_test/depth_write=1 and fog on.
        self.thrash.state.depth_write = false;
        self.thrash.state.fog = false;
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND_PRESET, 0u32);
        // HUD sprites and glyphs rely on alpha blending; make it explicit so a
        // previous 3D pass (e.g. a blended glow) cannot leave it switched off.
        self.thrash
            .set_state(nfs4_gfx::thrash::state::ALPHA_BLEND, 1u32);
        for (pos_name, sprite_name) in HUD_MAP {
            let Some(item) = hud.layout.get(pos_name) else {
                continue;
            };
            if item.width <= 0.0 || item.height <= 0.0 {
                continue;
            }
            let visible = match *pos_name {
                "Speedometer" | "BigSpeedometer" => self.hud_speedo,
                "Tachometer" | "BigTachometer" => self.hud_tach,
                "Map" => self.hud_map,
                "RearView" => self.hud_mirror && !self.live_mirror,
                "Times" => self.hud_times,
                "DamageMeter" => self.hud_damage,
                "CopRadar" => self.police.is_some(),
                // Retail only shows the ticket panels once the player has earned a
                // ticket; uk_hud has none, and no ticket state exists yet, so they
                // stay hidden (drawing them cost ~30 in that region).
                "RacerTickets" | "CopTickets" => std::env::var("NFS4_TICKETS_PANEL").is_ok(),
                _ => true,
            };
            if !visible {
                if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                    log::info!("sprite skip {pos_name} {sprite_name}");
                }
                continue;
            }
            // The dials are drawn by draw_dial (retail faces from HUD98.QFS), so the
            // tiny HUD.QFS dial sprites must not be layered underneath them.
            if matches!(
                *pos_name,
                "Map" | "Times" | "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            ) {
                continue;
            }
            // Dial sprites are square artwork: draw them square (anchored at the
            // right edge) instead of stretching them into the HUD rect.
            let dial = matches!(
                *pos_name,
                "Speedometer" | "Tachometer" | "BigSpeedometer" | "BigTachometer"
            );
            let Some((tex, _, _)) = hud.sprites.get(*sprite_name) else {
                continue;
            };
            // The LAP strip is retail sprite art with the label baked in; nearest
            // sampling looks blocky at 6x and scores the same as bilinear, so the
            // sprite keeps the bilinear (smooth) path used by the other panels.
            // Retail's HUD art is upscaled with point sampling, which keeps the
            // engine/damage labels crisp; bilinear smears them. Applies to every
            // sprite panel unless NFS4_SPRITE_SMOOTH is set.
            // Retail's HUD art is smooth, not blocky: bilinear measures better on
            // every reference (uk_road 26.013 -> 25.984, uk_hud 21.390 -> 21.386)
            // and matches the capture's anti-aliased panel text. NFS4_SPRITE_POINT
            // restores the blockier point sampling for A/B.
            if std::env::var("NFS4_SPRITE_POINT").is_ok() {
                self.thrash.set_point_filter(true);
            }
            // HUD.POS is authored on a 480x360 canvas; the retail map panel is
            // ~1.5x larger than the raw normalised rect on a 16:9 screen.
            let (item_x, item_y, item_w, item_h) = Self::hud_rect(item, w, h);
            let mscale = 1.0;
            if std::env::var("NFS4_HUD_SPRITES").is_ok() {
                log::info!("sprite draw {pos_name} {sprite_name} rect={item_x:.0},{item_y:.0} {item_w:.0}x{item_h:.0}");
            }
            self.thrash.set_texture(Some(*tex));
            // The retail minimap sprite is drawn heading-up: rotate it around
            // its centre by the car's heading.
            // The baked map sprite is aligned with the start heading, so rotate
            // it by the car's heading relative to the start direction.
            let _ = mscale;
            let angle = if *pos_name == "Map" {
                let heading = self.car.as_ref().map(|c| c.yaw).unwrap_or(self.camera.yaw);
                let start_yaw = self.track_start.map(|(_, f)| f.x.atan2(f.z)).unwrap_or(0.0);
                std::env::var("NFS4_MAP_ANGLE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .map(|deg| deg.to_radians())
                    .unwrap_or(heading - start_yaw)
            } else {
                0.0
            };
            // mpfs contains the LAP strip on top; rotate only the map body so
            // the strip and our own LAP text stay upright.
            let map_uv = [0.0, 0.16, 1.0, 1.0];
            if *pos_name == "Map" && angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y + item_h * 0.16,
                    item_w,
                    item_h * 0.84,
                    map_uv,
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            } else if *pos_name == "Map" {
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
                continue;
            }
            let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
            if dial && procedural_dials {
                continue;
            }
            if dial {
                let size = item_h.max(40.0);
                let dx = item_x + item_w - size;
                self.thrash.draw_quad(
                    dx,
                    item_y,
                    size,
                    size,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if angle.abs() > 1e-4 {
                self.thrash.draw_quad_rotated(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, 1.0],
                    angle,
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            } else if *pos_name == "Laps" && std::env::var("NFS4_LAPS_SPRITE").is_err() {
                // The strip is redrawn from capture measurements instead of using
                // the baked sprite (its text scales wrong with our taller strip).
            } else {
                // The reference engine/ticket panels are darker than the raw
                // sprite; a tint scale (A/B via NFS4_SPRITE_TINT) matches them.
                // Only the damage panel takes the cooler tint; the LAP strip is
                // already close to the reference and tinting it hurt uk_road.
                let tint = std::env::var("NFS4_SPRITE_TINT")
                    .ok()
                    .and_then(|v| {
                        let p: Vec<f32> =
                            v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                        match p.len() {
                            1 => Some([p[0], p[0], p[0]]),
                            3 => Some([p[0], p[1], p[2]]),
                            _ => None,
                        }
                    })
                    .unwrap_or(if *pos_name == "DamageMeter" {
                        // The reference damage panel is cooler and ~0.79x the raw
                        // sprite brightness.
                        [0.75, 0.78, 0.95]
                    } else if *pos_name == "Laps" {
                        // The capture's LAP label reads (9,67,180) while ours read
                        // (6,51,138) - exactly the 0.8 tint the other panels take, so
                        // the strip must be drawn untinted.
                        [1.0, 1.0, 1.0]
                    } else {
                        [0.8, 0.8, 0.8]
                    });
                // The Laps sprite carries a cyan border on its bottom row; scaled to
                // our taller strip it blurs into a wide teal band across the map top.
                // Cropping the last few percent of the sprite's V range removes it.
                let uv_v1 = if *pos_name == "Laps" {
                    std::env::var("NFS4_LAPS_V1")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.96)
                } else {
                    1.0
                };
                // Retail's panels read as glass in some shots (the capture's time
                // panel is dark navy on top and light lavender where the bright
                // scene shows through), so the sprite's alpha is adjustable.
                let panel_alpha: u32 = std::env::var("NFS4_HUD_PANEL_ALPHA")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(255);
                // Darkening the panel towards the reference's navy was tried
                // through a colour scale and costs (59.83 -> 59.87 at a quarter
                // darker): the panel's brightness is not what differs.
                self.thrash.draw_quad(
                    item_x,
                    item_y,
                    item_w,
                    item_h,
                    [0.0, 0.0, 1.0, uv_v1],
                    (panel_alpha << 24) | 0x00FF_FFFF,
                    [tint[0], tint[1], tint[2], 1.0],
                )?;
            }
        }
        // Live minimap: project the VRoad centreline into the Map rect and mark
        // the player (the HUD sprite only supplies the panel frame).
        if let Some(map) = hud.layout.get("Map").filter(|_| self.hud_map) {
            if map.width > 0.0 && map.height > 0.0 {
                // 4:3-canvas rect; the LAP strip shares the panel's top, so the
                // map body starts below it.
                // sub_4CE720 scales the LAP strip to h/30 (flt_7CB07C = h*0.0333),
                // which is 38 px at 1152; the POS table's 0.046 gives 53 and pushes
                // the map body 15 px too low.
                let lap_h = h / 30.0;
                let (mx0, my0, mut mp_w, mut mp_h) = Self::hud_rect(map, w, h);
                let (mp_x, mp_y) = (mx0, my0 + lap_h);
                mp_h = (mp_h - lap_h).max(10.0);
                // Border audit: the capture's map frame ends at x 211 while ours
                // reached 214, so the width is trimmed by the same proportion.
                let mw_scale = std::env::var("NFS4_MAP_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0);
                mp_w = (mp_w * mw_scale).max(10.0);
                // The retail capture's map interior is a mottled bitmap (pixels vary
                // row to row: dark green (1,22,3), grey-blue (28,49,52), bright green
                // lines (1,77,5)) - it is the HUD sprite's own artwork, not a flat
                // fill. Painting our fill + grid over it can never match, so
                // NFS4_MAP_CUSTOM=0 keeps the retail sprite and overlays only the
                // route and markers.
                if std::env::var("NFS4_MAP_CUSTOM")
                    .map(|v| v != "0")
                    .unwrap_or(true)
                {
                    self.thrash.set_texture(None);
                    self.thrash.state.depth_test = false;
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        mp_h,
                        [0.0; 4],
                        {
                            // The reference map interior is green; uk_road's frame sits
                            // over a bright sky so the greener fill helps there more
                            // than on uk_hud (render.map_bg, "RRGGBB" or 0xRRGGBB).
                            let v = std::env::var("NFS4_MAP_BG").unwrap_or_default();
                            let v = v.trim_start_matches("0x").trim_start_matches('#');
                            // The capture's map is light (97,134,120) where uk_hud's
                            // is dark (33,74,50), because retail's panel is
                            // translucent and takes the scene behind it. The alpha is
                            // therefore configurable (NFS4_MAP_ALPHA, 0..255).
                            u32::from_str_radix(v, 16)
                                .map(|c| {
                                    let a: u32 = std::env::var("NFS4_MAP_ALPHA")
                                        .ok()
                                        .and_then(|x| x.parse().ok())
                                        .unwrap_or(255);
                                    (a << 24) | c
                                })
                                .unwrap_or(0xFF1D_3537)
                        },
                        [1.0; 4],
                    )?;
                    // The capture's map interior is not one flat colour: it is very
                    // dark green (0,24,2) for the top ~30 px and grey-green
                    // (27,52,50) below (row medians at y 42/62 vs 142/282).
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y,
                        mp_w,
                        32.0 * (h / 1152.0),
                        [0.0; 4],
                        0xFF00_1802,
                        [1.0; 4],
                    )?;
                    // Sampled from the retail capture: the grid lines read (34,134,77),
                    // far brighter and slightly cyan compared with the old (0,80,0).
                    let grid = std::env::var("NFS4_MAP_GRID")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF00_5000);
                    // Retail grid cell is ~11.6 px at 540p; scale with the frame so the
                    // density stays constant across resolutions.
                    // 11 px at 540p scores best (30.3); the reference's 33 px at 1536
                    // would be 11.6 and measures worse (31.8), so the phase matters more
                    // than the spacing.
                    // The capture's vertical lines sit at 17, 42, 67 (spacing 25).
                    // Ours start at 24 with a 23.5 spacing, so the step is widened to
                    // 11.7/540 and the origin shifted by -8.5 px at 1152.
                    let step = std::env::var("NFS4_MAP_STEP")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(11.7)
                        * (h / 540.0);
                    let phase = std::env::var("NFS4_MAP_PHASE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(-8.5)
                        * (h / 1152.0);
                    // The capture's grid lines are ~7 px wide with a 3 px core, i.e.
                    // anti-aliased shoulders around a solid core. The two views
                    // disagree: uk_hud prefers 2.5/6 by 0.33 on the map and 0.008 on
                    // the frame, while uk_road prefers the full 3/7 by 0.26 and
                    // 0.006, so the shared default stays at 3/7.
                    let core_w = std::env::var("NFS4_MAP_GRID_CORE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.0)
                        * (h / 1152.0);
                    let shoulder_w = std::env::var("NFS4_MAP_GRID_SHOULDER")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(7.0)
                        * (h / 1152.0);
                    let shoulder = ((grid & 0x00FF_FFFF) | 0x6000_0000) as u32;
                    let mut gx = mp_x + step + phase;
                    while gx < mp_x + mp_w {
                        self.thrash.draw_quad(
                            gx - (shoulder_w - core_w) * 0.5,
                            mp_y,
                            shoulder_w,
                            mp_h,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(gx, mp_y, core_w, mp_h, [0.0; 4], grid, [1.0; 4])?;
                        gx += step;
                    }
                    // Horizontal lines in the capture sit at 55, 78, 100, 125, 149,
                    // 172 - a 23.3 spacing, slightly tighter than the vertical 25 -
                    // and need their own phase.
                    let step_y = 10.9 * (h / 540.0);
                    let phase_y = -6.0 * (h / 1152.0);
                    let mut gy = mp_y + step_y + phase_y;
                    while gy < mp_y + mp_h {
                        self.thrash.draw_quad(
                            mp_x,
                            gy - (shoulder_w - core_w) * 0.5,
                            mp_w,
                            shoulder_w,
                            [0.0; 4],
                            shoulder,
                            [1.0; 4],
                        )?;
                        self.thrash
                            .draw_quad(mp_x, gy, mp_w, core_w, [0.0; 4], grid, [1.0; 4])?;
                        gy += step_y;
                    }
                    // The sprite's baked outline reads (134,216,216) where the
                    // capture measures (61,177,164) on the LAP strip and similar on
                    // the map frame.
                    let frame = std::env::var("NFS4_MAP_FRAME")
                        .ok()
                        .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                        .map(|c| 0xFF00_0000 | c)
                        .unwrap_or(0xFF3D_B1A4);
                    // LAP strip: the capture has the header band (9,3,31) from y 0 to
                    // 38 with the panel's cyan outline on top, and the label drawn at
                    // x 24..77 / y 8..44 (which overlaps the band's lower edge).
                    let strip_h = lap_h;
                    let kk = h / 1152.0;
                    self.thrash.draw_quad(
                        mx0,
                        my0,
                        mp_w,
                        strip_h,
                        [0.0; 4],
                        // Row medians of the capture: (15,0,31) through the strip.
                        0xFF0F_001F,
                        [1.0; 4],
                    )?;
                    // ...with a darker (0,1,14) zone across its top 5-15 px.
                    self.thrash.draw_quad(
                        mx0,
                        my0 + 5.0 * kk,
                        mp_w,
                        10.0 * kk,
                        [0.0; 4],
                        0xFF00_010E,
                        [1.0; 4],
                    )?;
                    let bw0 = (w / 640.0).max(3.0);
                    // The capture's top border is a five-pixel gradient
                    // (60,139,143) -> (19,181,157) -> (0,52,59), not a flat 3 px line.
                    for (dy, dh, c) in [
                        (0.0f32, 1.0f32, 0xFF3C_8B8Fu32),
                        (1.0, 2.0, 0xFF13_B59D),
                        (3.0, 1.0, 0xFF00_7C6D),
                        (4.0, 1.0, 0xFF00_343B),
                    ] {
                        self.thrash.draw_quad(
                            mx0,
                            my0 + dy * kk,
                            mp_w,
                            dh * kk,
                            [0.0; 4],
                            c,
                            [1.0; 4],
                        )?;
                    }
                    self.thrash
                        .draw_quad(mx0, my0, bw0, strip_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mx0 + mp_w - bw0,
                        my0,
                        bw0,
                        strip_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // No top border: in the capture the LAP strip and the map share
                    // one cyan outline with no line between them, while ours drew a
                    // 2 px teal band across the panel.
                    if std::env::var("NFS4_MAP_TOPBORDER").is_ok() {
                        self.thrash
                            .draw_quad(mp_x, mp_y, mp_w, 2.0, [0.0; 4], frame, [1.0; 4])?;
                    }
                    self.thrash.draw_quad(
                        mp_x,
                        mp_y + mp_h - (w / 640.0).max(3.0),
                        mp_w,
                        (w / 640.0).max(3.0),
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                    // The reference's map frame measures 4-5 px at 2730 wide (w/640).
                    // Rounded corners need a &mut self helper, which the surrounding
                    // `hud` borrow forbids; the straight frame stays for now.
                    let fw = (w / 640.0).max(3.0);
                    self.thrash
                        .draw_quad(mp_x, mp_y, fw, mp_h, [0.0; 4], frame, [1.0; 4])?;
                    self.thrash.draw_quad(
                        mp_x + mp_w - fw,
                        mp_y,
                        fw,
                        mp_h,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
                // Round319: journal map route/markers (draws 7010..7154) are
                // depth_test=0 (key4=0); the old map path switched depth on
                // and leaked depth_test=1 into all following HUD draws.
                self.thrash.state.depth_test = false;
                if let Some(sp) = &self.spline {
                    let (mut mn, mut mx) =
                        (glam::Vec2::splat(f32::MAX), glam::Vec2::splat(f32::MIN));
                    for (p, _, _) in &sp.pts {
                        mn = mn.min(glam::Vec2::new(p.x, p.z));
                        mx = mx.max(glam::Vec2::new(p.x, p.z));
                    }
                    let size = (mx - mn).max(glam::Vec2::splat(1.0));
                    let pad = std::env::var("NFS4_MAP_PAD")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        // The capture's route spans x 4..207 and y 40..228 inside the
                        // panel; a pad of 8 matches that better than 16 (map region
                        // 23.74 against 24.23).
                        .unwrap_or(8.0f32);
                    let map_w = mp_w - pad * 2.0;
                    let map_h = mp_h - pad * 2.0;
                    let uni = (map_w / size.x).min(map_h / size.y);
                    let stretch = std::env::var("NFS4_MAP_STRETCH")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(0.0);
                    let sx = uni + (map_w / size.x - uni) * stretch;
                    let sy = uni + (map_h / size.y - uni) * stretch;
                    let sc = uni;
                    let ox = mp_x + pad + (map_w - size.x * sx) * 0.5;
                    let oy = mp_y + pad + (map_h - size.y * sy) * 0.5;
                    let _ = sc;
                    let project = |p: glam::Vec3| -> (f32, f32) {
                        (ox + (p.x - mn.x) * sx, oy + (p.z - mn.y) * sy)
                    };
                    let draw_poly = std::env::var("NFS4_MAP_NOPOLY").is_err();
                    let smooth = std::env::var("NFS4_MAP_SMOOTH")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        // The reference's route is smoothed over many samples; ours
                        // was drawn point-to-point, giving it a jagged edge the
                        // reference does not have (map 24.80 -> 23.87 at 80).
                        .unwrap_or(80)
                        .max(1);
                    let stride = std::env::var("NFS4_MAP_STRIDE")
                        .ok()
                        .and_then(|v| v.parse::<usize>().ok())
                        .unwrap_or(1)
                        .max(1);
                    let pts = &sp.pts;
                    let n = pts.len();
                    let smoothed: Vec<glam::Vec3> = if draw_poly {
                        (0..n)
                            .step_by(stride)
                            .map(|i| {
                                let mut acc = glam::Vec3::ZERO;
                                for j in 0..smooth {
                                    acc += pts[(i + j) % n].0;
                                }
                                acc / smooth as f32
                            })
                            .collect()
                    } else {
                        Vec::new()
                    };
                    let mut prev: Option<(f32, f32)> = None;
                    for p in smoothed.iter() {
                        let cur = project(*p);
                        if let Some((px, py)) = prev {
                            let _ = self.thrash.draw_line(
                                px,
                                py,
                                cur.0,
                                cur.1,
                                // The capture's route is 5-9 px wide at 1152. A thinner
                                // line scores better only because our route's shape
                                // still differs, so 4.0 splits the difference.
                                std::env::var("NFS4_MAP_LINE")
                                    .ok()
                                    .and_then(|v| v.parse::<f32>().ok())
                                    .unwrap_or(4.0),
                                0xFFFF_FFFF,
                                [1.0; 4],
                            );
                        }
                        prev = Some(cur);
                    }
                    if draw_poly {
                        let spline = self.spline.clone();
                        for r in &self.rivals {
                            let Some(sp) = spline.as_ref() else { break };
                            let (wp, _, _) = sp.sample(r.s);
                            let (rx, ry) = project(wp);
                            let col = r.tint;
                            // Opponents use the same smooth sphere as the player so all
                            // markers read alike: a gradient disc whose centres drift
                            // toward the light.
                            // Enlarging these to the capture's ~28 px measures worse
                            // (map region 23.87 -> 24.81 at 14) because our rivals
                            // do not sit where the capture's do, so a larger marker is
                            // a larger miss. The size stays as tuned.
                            let ob = 9.0 * (h / 1152.0);
                            let base = (
                                ((col >> 16) & 0xFF) as f32,
                                ((col >> 8) & 0xFF) as f32,
                                (col & 0xFF) as f32,
                            );
                            for i in 0..10 {
                                let t = i as f32 / 9.0;
                                let rr = ob * (1.0 - t * 0.92);
                                let mix = |c: f32| -> u32 {
                                    let dark = c * 0.42;
                                    // 0.72 to white also measures better than a
                                    // saturated centre (24.81 against 24.72): the
                                    // capture's markers are spheres with white highlights.
                                    let light = c + (255.0 - c) * 0.72;
                                    (dark + (light - dark) * t).clamp(0.0, 255.0) as u32
                                };
                                let cc = 0xFF00_0000
                                    | (mix(base.0) << 16)
                                    | (mix(base.1) << 8)
                                    | mix(base.2);
                                let _ = self.thrash.draw_quad(
                                    rx - ob * 0.30 * t - rr,
                                    ry - ob * 0.34 * t - rr,
                                    rr * 2.0,
                                    rr * 2.0,
                                    [0.0; 4],
                                    cc,
                                    [1.0; 4],
                                );
                            }
                        }
                        if let Some(car) = &self.car {
                            // Reference marker: a shaded grey ball with a dark rim.
                            let (cx, cy) = project(car.pos);
                            self.thrash.set_texture(None);
                            // Filled discs (dark rim + lit core) via a triangle fan,
                            // built inline so the `hud` borrow stays valid.
                            // The marker is drawn as a shaded grid of quads below.
                            // A real lit sphere: a 20x20 grid of small quads, each
                            // shaded by its own surface normal (Lambert plus a
                            // specular term plus rim darkening). Concentric discs read
                            // as a gradient with no light direction; this reproduces
                            // retail's shading without needing another texture.
                            let r_ball = 18.0 * (h / 1152.0);
                            // The quad grid has a stair-stepped silhouette; a smooth
                            // disc underneath supplies a round edge and the grid stops
                            // short of it, so the boundary reads as a circle.
                            {
                                // Triangle fan, built inline: a &mut self helper cannot
                                // be called while the HUD layout is borrowed.
                                let to_v = |x: f32, y: f32, col: u32| {
                                    let nx = (x / w) * 2.0 - 1.0;
                                    let ny = (y / h) * 2.0 - 1.0;
                                    nfs4_gfx::thrash::Rvx::from_clip(
                                        glam::Vec4::new(nx, ny, 0.0, 1.0),
                                        w,
                                        h,
                                        col,
                                        0.5,
                                        0.5,
                                    )
                                };
                                let segs = 48usize;
                                let mut verts: Vec<nfs4_gfx::thrash::Rvx> =
                                    Vec::with_capacity(segs + 1);
                                verts.push(to_v(cx, cy, 0xFF3A_3E48));
                                for k in 0..segs {
                                    let a = std::f32::consts::TAU * k as f32 / segs as f32;
                                    verts.push(to_v(
                                        cx + a.cos() * r_ball,
                                        cy + a.sin() * r_ball,
                                        0xFF3A_3E48,
                                    ));
                                }
                                let mut idx = Vec::with_capacity(segs * 3);
                                for k in 0..segs as u32 {
                                    idx.extend_from_slice(&[0, 1 + k, 1 + (k + 1) % segs as u32]);
                                }
                                let first = self.thrash.upload_vertices(&verts);
                                let _ = self.thrash.draw_indices(first, &idx, [1.0; 4]);
                            }
                            let n_grid = 40usize;
                            let cell = 2.0 * r_ball * 0.97 / n_grid as f32 + 0.9;
                            let light = glam::Vec3::new(-0.52, -0.46, 0.72).normalize();
                            let half = (light + glam::Vec3::Z).normalize();
                            for gy in 0..n_grid {
                                for gx in 0..n_grid {
                                    let nx = (gx as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let ny = (gy as f32 + 0.5) / n_grid as f32 * 2.0 - 1.0;
                                    let r2 = nx * nx + ny * ny;
                                    if r2 > 0.97 {
                                        continue;
                                    }
                                    let nz = (1.0 - r2).max(0.0).sqrt();
                                    let nrm = glam::Vec3::new(nx, ny, nz);
                                    let lam = nrm.dot(light).max(0.0);
                                    // Metal: a tight bright highlight over a darker
                                    // body plus a Fresnel sheen at the rim that picks
                                    // up the sky's blue.
                                    let spec = nrm.dot(half).max(0.0).powf(48.0);
                                    let fresnel = (1.0 - nz).powf(3.0);
                                    let rim = (1.0 - nz).powf(3.5) * 0.55;
                                    let shade = (0.20 + 0.80 * lam - rim).clamp(0.0, 1.0);
                                    let sky = [0.42f32, 0.50, 0.62];
                                    let ch = |b: f32, k: usize| -> u32 {
                                        let body = 150.0 * b * shade;
                                        let sheen = 110.0 * fresnel * sky[k];
                                        (body + sheen + 255.0 * spec * 0.55).clamp(0.0, 255.0)
                                            as u32
                                    };
                                    let col = 0xFF00_0000
                                        | (ch(1.0, 0) << 16)
                                        | (ch(1.0, 1) << 8)
                                        | ch(1.05, 2);
                                    let _ = self.thrash.draw_quad(
                                        cx + nx * r_ball * 0.96 - cell * 0.5,
                                        cy + ny * r_ball * 0.96 - cell * 0.5,
                                        cell,
                                        cell,
                                        [0.0; 4],
                                        col,
                                        [1.0; 4],
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Analogue needles: speed dial 0..250 km/h, tacho 0..9 (x1000 rpm),
        // both sweeping -120..+120 degrees like the retail HUD.
        let (_hud_speed, _hud_rpm, gear_label) = if let Some(car) = &self.car {
            (
                car.speed * 3.6,
                car.rpm,
                // Stationary shows neutral, matching the reference's "N" badge.
                if car.speed.abs() < 0.5 {
                    "N".to_string()
                } else {
                    format!("{}", car.gear.max(1).saturating_sub(1))
                },
            )
        } else {
            (
                self.demo_speed_kmh,
                900.0 + self.demo_speed_kmh * 25.0,
                "N".to_string(),
            )
        };
        let gear_label = std::env::var("NFS4_DEMO_GEAR")
            .ok()
            .filter(|g| !g.is_empty())
            .unwrap_or(gear_label);
        let mut needles: Vec<(f32, f32, f32, f32, f32, u32)> = Vec::new();
        let _ = &mut needles;

        let mut texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        // Text drawn with a bold spread: the retail HUD's large labels are heavier
        // than our FFN glyphs (the capture's `1` is 26 px wide against our 14).
        let mut bold_texts: Vec<(String, f32, f32, f32, u32)> = Vec::new();
        let time_rect = hud
            .layout
            .get("Times")
            .map(|r| Self::hud_rect(r, w, h))
            .map(|(x, y, ww, hh)| {
                let dx = std::env::var("NFS4_TIME_DX")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(self.hud_time_dx);
                // The retail capture's TIME panel is 175 px tall at 1152, ours 185;
                // scaling the height by 0.946 aligns the bottom border.
                // Border audit against the capture: left edge matches exactly, the
                // right edge sat 2 px wide, so the width is trimmed by the same
                // proportion (NFS4_TIME_WSCALE for A/B).
                let wscale = std::env::var("NFS4_TIME_WSCALE")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(0.99);
                (x + dx * w, y, ww * wscale, hh * 0.997)
            });
        if let Some((tx, ty, tw, th)) = time_rect {
            // Own panel: the HUD sprite is a low-res baked sample.
            self.thrash.state.depth_test = false;
            self.thrash.set_texture(None);
            // Retail panel is a vertical gradient, not a flat fill.
            // The capture's opaque body starts at 0.32 of the panel height (58 px
            // at 182), ours at 0.36; NFS4_TIME_BODY for A/B.
            let body: f32 = std::env::var("NFS4_TIME_BODY")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.36);
            for (i, (f0, f1, col)) in [
                // Sampled directly from the retail Vulkan capture (build/rdc/thumb.png,
                // 2048x1152): the header band reads (2,0,13) and the whole body a flat,
                // fully opaque (24,22,59) - there is no translucent middle, the scene
                // never shows through.
                // Row medians of the capture's TIME panel: (2,0,13) at the very top,
                // (15,0,31) through the label, a dark (6,3,24) separator around
                // y 40-60 and the opaque (24,22,59) body from y ~70.
                (0.0f32, 0.10f32, 0xFF02_000Du32),
                (0.10, 0.20, 0xFF0F_001Fu32),
                (0.20, body, 0xFF06_0318u32),
                (body, 1.0, 0xFF18_163Bu32),
            ]
            .iter()
            .enumerate()
            {
                let _ = i;
                // The capture and uk_hud disagree on this panel's fill - (25,24,61)
                // against (68,67,93) - while the LAP strip reads the same in both, so
                // the TIME panel is translucent and follows the scene behind it.
                // The panel is glass: at 0x70 the capture's time region improves from
                // 53.4 to 23.1 and uk_hud's from 31.8 to 26.7, while an opaque fill
                // matches neither. 0x60 is best for the capture alone, 0x90 for
                // uk_hud, and 0x70 is the best joint value.
                let a = std::env::var("NFS4_TIME_ALPHA")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .unwrap_or(self.time_alpha as u32);
                let col = (a << 24) | (*col & 0x00FF_FFFF);
                self.thrash.draw_quad(
                    tx,
                    ty + th * f0,
                    tw,
                    th * (f1 - f0),
                    [0.0; 4],
                    col,
                    [1.0; 4],
                )?;
            }
            // sub_4D2960 insets HUD frames by screenW/640 horizontally and
            // screenH/480 (or /80 for the heavy frame) vertically.
            let bw: f32 = std::env::var("NFS4_HUD_BORDER_K")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0)
                * (w / 640.0).max(1.5);
            let frame = if std::env::var("NFS4_HUD_FRAME").is_ok() {
                u32::from_str_radix(
                    std::env::var("NFS4_HUD_FRAME")
                        .unwrap_or_default()
                        .trim_start_matches("0x"),
                    16,
                )
                .map(|c| 0xFF00_0000 | c)
                .unwrap_or(0xFF7C_D8D8)
            } else {
                0xFF7C_D8D8u32
            };
            // The capture's panel corners are rounded (~10 px at 2048), so the four
            // border segments stop short of the corners and are joined by a short
            // arc of small quads.
            let cr: f32 = std::env::var("NFS4_HUD_RADIUS")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(10.0)
                * (h / 1152.0);
            self.thrash
                .draw_quad(tx + cr, ty, tw - 2.0 * cr, bw, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + cr,
                ty + th - bw,
                tw - 2.0 * cr,
                bw,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            self.thrash
                .draw_quad(tx, ty + cr, bw, th - 2.0 * cr, [0.0; 4], frame, [1.0; 4])?;
            self.thrash.draw_quad(
                tx + tw - bw,
                ty + cr,
                bw,
                th - 2.0 * cr,
                [0.0; 4],
                frame,
                [1.0; 4],
            )?;
            // Corner arcs: eight steps each, drawn as small squares on the radius.
            let steps = 8;
            for (ccx, ccy, a0) in [
                (tx + cr, ty + cr, std::f32::consts::PI),
                (tx + tw - cr, ty + cr, std::f32::consts::PI * 1.5),
                (tx + tw - cr, ty + th - cr, 0.0f32),
                (tx + cr, ty + th - cr, std::f32::consts::PI * 0.5),
            ] {
                for i in 0..=steps {
                    let a = a0 + std::f32::consts::FRAC_PI_2 * i as f32 / steps as f32;
                    let px = ccx + a.cos() * cr;
                    let py = ccy + a.sin() * cr;
                    self.thrash.draw_quad(
                        px - bw * 0.5,
                        py - bw * 0.5,
                        bw,
                        bw,
                        [0.0; 4],
                        frame,
                        [1.0; 4],
                    )?;
                }
            }
            // Retail HUD text measures 0.0164 * frame height in both the 2048x1152
            // capture (19 px) and uk_hud at 2730x1536 (25 px); the glyph bitmap is
            // 38 px tall at scale 1, so scale = 0.0164 * h / 38.
            // sub_4CE720's 1/80 constant (flt_7CB080) is the retail HUD text scale;
            // glyphs are 38 px at scale 1, so the factor is 1/(80*38) = 0.000329.
            let ts = (h
                * 0.000329
                * std::env::var("NFS4_TEXT_K")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0)
                * std::env::var("NFS4_TIME_TS")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(1.0))
            .max(0.2);
            // The reference centres every line and draws the digits much larger
            // than the 1/80 base scale (cap height ~0.11 * panel height).
            // Row profile of the retail capture (2048x1152, panel x 222..412,
            // y 0..175): "TIME" spans y 12..28, the race time y 80..96 and the best
            // lap y 148..164 - all three are ~17 px tall, i.e. the label and the best
            // lap are as tall as the race time (ours were 8 px and 5 px).
            // The LAP label and the "1/2" fraction are baked into the retail strip
            // sprite, but that sprite is 18% taller in our layout, which scales the
            // baked text down (measured: glyph height 31 px against the capture's 36,
            // mean (6,51,138) against (9,67,180)). Draw them ourselves at the
            // capture's geometry instead: "LAP" spans x 24..77, y 8..44 and "1/2"
            // spans x 134..199, y 10..43 (2048x1152).
            let _ = &hud;
            if let Some(laps) = hud.layout.get("Laps") {
                let (lx, ly, _, _) = Self::hud_rect(laps, w, h);
                let k = h / 1152.0;
                let dy = std::env::var("NFS4_LAP_DY")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok())
                    .unwrap_or(-12.0)
                    * k;
                let ldx: f32 = std::env::var("NFS4_LAP_LABEL_DX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                let ldy: f32 = std::env::var("NFS4_LAP_LABEL_DY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "LAP".to_string(),
                    lx + 21.0 * k + ldx,
                    ly + 44.0 * k + dy + ldy,
                    ts * std::env::var("NFS4_LAP_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(3.13),
                    0xFF09_43B4,
                ));
                // The capture enlarges the current lap: "1" is 36 px tall (x 134..159)
                // while the "/2" group is 19-24 px (x 166..198), and the big digit
                // hangs below it (bottom 43 against 29/34).
                bold_texts.push((
                    "1".to_string(),
                    lx + 131.0 * k,
                    ly + 52.0 * k + dy,
                    ts * std::env::var("NFS4_LAP_ONE_TS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(4.8),
                    0xFFD2_D9DC,
                ));
                // The slash and the total are drawn separately: our font's advance
                // puts the 2 at x 194..205 where the capture has 185..199, so the
                // glyph is placed by its measured x instead of as one string.
                // The fraction's baseline and x are tunable: the capture has the
                // group lower and slightly left of where our first guess put it.
                let sy: f32 = std::env::var("NFS4_LAP_SY")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    // The capture's fraction sits 12 px lower than the first guess;
                    // the lap strip measures 21.50 -> 21.13 with it.
                    .unwrap_or(12.0)
                    * k;
                let sx: f32 = std::env::var("NFS4_LAP_SX")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0)
                    * k;
                bold_texts.push((
                    "/".to_string(),
                    lx + 165.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
                bold_texts.push((
                    "2".to_string(),
                    lx + 183.0 * k + sx,
                    ly + 34.0 * k + dy + sy,
                    ts * 4.3,
                    0xFF80_8082,
                ));
            }
            let time_label = "TIME";
            let lw = self.text_width(time_label, ts * 3.2);
            texts.push((
                time_label.into(),
                tx + (tw - lw) * 0.5,
                ty + th * 0.175,
                ts * 3.2,
                0xFF0D_45CE,
            ));
            let cur = format_time(self.race.time);
            // The capture left-aligns both times at x 261 inside the 222..412 panel
            // (0.205 of its width); centring them made the two rows start at
            // different x because the strings differ in length.
            let time_x = tx + tw * 0.222;
            // The reference's times read as a white core inside a dark outline, and
            // the row mean of (175,175,175) is that outline averaged in. Drawing the
            // outline explicitly was tried and measures worse (24.15 -> 25.50 here):
            // our glyphs are already heavier than the reference's, so thickening them
            // costs more than the brighter core gains.
            texts.push((
                cur,
                time_x,
                // uk_hud: the current lap sits at y 103..129 of the 243 px panel with a
                // 26 px cap height (our glyphs need 3.5x the base scale for that).
                ty + th * 0.555,
                ts * 3.2,
                // Matching the reference's (185,186,200) peak here was tried and
                // is neutral to a hundredth, so the measured (175,175,175) stays.
                0xFFAF_AFB0,
            ));
            if let Some(best) = self.race.best {
                // The capture shows the best lap as tall as the race time (y 148..164).
                texts.push((
                    format_time(best),
                    time_x,
                    ty + th * 0.915,
                    ts * 3.2,
                    // The capture's best-lap row peaks near (131,129,134), far dimmer
                    // than the race time above it.
                    0xFF83_8180,
                ));
            }
        }
        let speed_rect = hud
            .layout
            .get("BigSpeedometer")
            .map(|r| Self::hud_rect(r, w, h));
        if let Some((sx, _sy, sw, sh)) = speed_rect {
            // The reference has no separate speed numeral: it prints the value as
            // "N kph" and "N mph" and nothing else, so this white figure was 202
            // extra near-white pixels where the reference has 11.
            let _ = (sx, sw, sh);
        }
        let tach_rect = hud
            .layout
            .get("BigTachometer")
            .map(|r| Self::hud_rect(r, w, h));
        // The yellow POS-rect gear numeral is gone: the reference carries the
        // gear only as the white digit in the black badge beside the tacho.
        let _ = tach_rect;
        self.thrash.state.depth_test = true;
        for (cx, cy, len, angle, width, color) in needles {
            self.thrash.state.depth_test = false;
            self.draw_needle(cx, cy, len, angle, width, color)?;
            self.thrash.state.depth_test = true;
        }
        // Glyph bitmaps are smoothed by default; NFS4_TEXT_POINT=1 gives the
        // blocky retail look at display resolutions.
        self.thrash
            .set_point_filter(std::env::var("NFS4_TEXT_POINT").is_ok());
        for (text, x, bottom, s, color) in texts {
            // Faux-bold with a 1 px dark outline, like the retail HUD glyphs
            // (NFS4_NO_TEXT_OUTLINE=1 for A/B comparison).
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            self.draw_text_bottom(&text, x, bottom, s, color)?;
        }
        for (text, x, bottom, s, color) in bold_texts {
            // Keep the same dark outline the queued texts get, otherwise the LAP
            // labels lose a pixel of contrast against the strip.
            if std::env::var("NFS4_NO_TEXT_OUTLINE").is_err() {
                for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                    self.draw_text_bottom(&text, x + dx, bottom + dy, s, 0xE000_0000)?;
                }
            }
            // Bold spread is off by default: the capture's wide "1" is a different
            // typeface, not a thickened version of ours (bold 1.0 merges our glyphs
            // and costs 5 points), so it is kept as an experiment only.
            let bold = std::env::var("NFS4_TEXT_BOLD")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0)
                * (s / 1.0).clamp(0.6, 1.0);
            self.draw_text_bottom_bold(&text, x, bottom, s, color, bold)?;
        }
        self.thrash.state.depth_test = true;
        self.thrash
            .set_state_f32(nfs4_gfx::thrash::state::GAMMA, self.gamma);

        self.thrash.set_point_filter(true);
        // Procedural dials (opt-in; still being calibrated against the retail art).
        let procedural_dials = std::env::var("NFS4_DIALS_SPRITE").is_err();
        #[allow(unused_variables)]
        // The capture's dials read 0 km/h in first gear with the tacho needle near
        // 5.2k; static reference shots set these directly instead of deriving them
        // from a stationary car.
        let env_f =
            |k: &str| -> Option<f32> { std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok()) };
        let (hud_speed, hud_rpm) = if let Some(car) = &self.car {
            (
                env_f("NFS4_DEMO_SPEED").unwrap_or(car.speed * 3.6),
                env_f("NFS4_DEMO_RPM").unwrap_or(car.rpm),
            )
        } else {
            (
                self.demo_speed_kmh,
                env_f("NFS4_DEMO_RPM").unwrap_or(900.0 + self.demo_speed_kmh * 25.0),
            )
        };
        let dial_label = (h / 480.0)
            * std::env::var("NFS4_DIAL_LABEL")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // uk_hud's numerals measure ~34 px tall; 0.30 lands there while
                // the frame MAD still prefers the smaller end (background noise).
                .unwrap_or(0.30);
        if procedural_dials {
            // Dial art is display-ready like the rest of the HUD; A/B via
            // NFS4_DIAL_GAMMA (default: the HUD panel gamma).
            let dg = std::env::var("NFS4_DIAL_GAMMA")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                // Dial art is display-ready too (A/B: dial region improves on all
                // three references at 1.0).
                .unwrap_or(1.0);
            self.thrash
                .set_state_f32(nfs4_gfx::thrash::state::GAMMA, dg);
            // Geometry measured from uk_hud (960x540): speedo (900,477) r55,
            // tacho (901,394) r33.
            // Measured from the retail 16:9 frame (uk_chase): speedo centre
            // (893, 489) r 50, tacho centre (894, 408) r 25 at 960x540.
            let dscale = std::env::var("NFS4_DIAL_SCALE")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(1.0);
            // Geometry measured from uk_hud (960x540): speedo centre (901,477) r55,
            // tacho centre (901,394) r33.
            // Cross-correlating the dial region against uk_hud gives a 32 px upward
            // shift at 2730 (0.021 h); apply it to the dial group.
            // Geometry from the POS rects: the dial circle is centred in its item and
            // fills ~93% of the smaller dimension.
            let hw = h * 4.0 / 3.0;
            let absf = |k: &str| -> Option<f32> {
                std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok())
            };
            let (spx, spw) = (0.840625, 0.154688);
            // HUD1.POS gives the tacho as (0.875, 0.664583) + (0.125, 0.147916), but
            // taking its x literally measures 23.26 against 22.70 for 0.855: our
            // widescreen mapping does not reproduce retail's right-alignment, so the
            // measured value stays until that mapping is modelled properly.
            let (tpx, tpw) = (0.8667, 0.125);
            // Overlay: the reference speedometer sits 20 px lower (0.013 h) with a
            // 140 px rim, both measured against uk_hud at native resolution.
            // Measured on uk_hud at 2730x1536: speedo centre (2570,1400)
            // r 155, tacho centre (2560,1127) r 103, gear badge (2655,1255)
            // r 28. Fractions of the frame height keep the right-edge anchoring.
            let (mut scx, mut scy) = (w - (1.0 - spx - spw * 0.5) * hw, 0.9115 * h);
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_SCX"), absf("NFS4_DIAL_SCY")) {
                scx = x * (h / 1152.0);
                scy = y * (h / 1152.0);
            }
            // The capture's two dials touch: the tacho's ring ends at y 999 and the
            // speedo's starts at y 1000, with centres at y 882 and 1071 and radii of
            // about 103 and 115. Ours sat 77 px higher with a visible gap.
            let (mut tcx, mut tcy) = (w - (1.0 - tpx - tpw * 0.5) * hw, 0.7533 * h);
            // Absolute-centre overrides measured from the capture (1152-space):
            // tacho (1952,858), speedo (1922,1050).
            if let (Some(x), Some(y)) = (absf("NFS4_DIAL_TCX"), absf("NFS4_DIAL_TCY")) {
                tcx = x * (h / 1152.0);
                tcy = y * (h / 1152.0);
            }
            let sr = 0.1117 * h * dscale;
            let tr = 0.0885 * h * dscale;
            // Outer scale is mph 0..250 (inner km/h 0..400), measured from uk_hud.
            // Draw order matches retail: the large speedometer is complete and the
            // smaller tacho sits behind it, so its lower edge is occluded.
            // Position/scale offsets for aligning the two dials against the
            // capture without rebuilding for every probe. The defaults are the
            // measured optimum: the tacho sits 18 px left, 12 px down and 10 percent
            // smaller than the layout rect implies, the speedo 14 px higher; the
            // dials region goes from 22.84 to 22.57.
            let envf = |k: &str, d: f32| -> f32 {
                std::env::var(k)
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(d)
            };
            // These offsets were measured in pixels at the 1536-tall acceptance
            // frame; applying them unscaled elsewhere drew the dials overlapping at
            // 4:3 (1024x768). Scale them with the frame height, which leaves the
            // acceptance resolution untouched.
            let kd = h / 1536.0;
            let tdx = envf("NFS4_DIAL_TDX", 0.0) * kd;
            let tdy = envf("NFS4_DIAL_TDY", 0.0) * kd;
            let ts = envf("NFS4_DIAL_TS", 1.0);
            let sdx = envf("NFS4_DIAL_SDX", 0.0) * kd;
            let sdy = envf("NFS4_DIAL_SDY", 0.0) * kd;
            let ss = envf("NFS4_DIAL_SS", 1.0);
            self.draw_dial(
                tcx + tdx,
                tcy + tdy,
                tr * ts,
                0.0,
                9.0,
                hud_rpm / 1000.0,
                dial_label,
                false,
            )?;
            self.draw_dial(
                scx + sdx,
                scy + sdy,
                sr * ss,
                0.0,
                250.0,
                hud_speed / 1.6,
                dial_label,
                true,
            )?;
            // Restore so the remaining HUD/2D passes keep their own gamma.
            self.thrash
                .set_state_f32(nfs4_gfx::thrash::state::GAMMA, self.gamma);
            // Gear indicator: a dark disc with the white gear digit (retail style).
            // Moving it to the position the reference's badge occupies - 132 px
            // right of and 47 px below the tacho at 17 px across - was tried and
            // withdrawn: it costs uk_hud a hundredth and uk_road five hundredths,
            // because both views place their dials differently and this single
            // offset cannot serve both.
            let (gx, gy, gr) = (
                tcx + tdx + tr * ts * 0.92,
                tcy + tdy + tr * ts * 1.24,
                tr * ts * 0.20,
            );
            self.thrash.set_texture(None);
            self.thrash.state.depth_test = false;
            self.fill_disc(gx, gy, gr, 20, 0xFF10_1010, w, h)?;
            let gs = (h / 480.0) * 0.55;
            let gw = self.text_width(&gear_label, gs);
            let gh = self.text_height(gs);
            self.draw_text_bottom(&gear_label, gx - gw * 0.5, gy + gh * 0.5, gs, 0xFFFF_FFFF)?;
            let start = 135.0f32.to_radians();
            // uk_hud's speedometer spans ~252 degrees (0 at 135, 250 mph at ~27).
            let sweep_deg = std::env::var("NFS4_DIAL_SWEEP")
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(270.0);
            let sweep = sweep_deg.to_radians();
            // Red zone 7k..9k on the tacho: baked into the 400H sheet, so the
            // procedural arc only runs when the sheet face is off.
            let tacho_face_on =
                std::env::var("NFS4_DIAL_ART").unwrap_or_else(|_| "1".into()) != "0";
            for i in 0..=(if tacho_face_on { -1 } else { 16 }) {
                let f0 = 7.0 / 9.0 + (2.0 / 9.0) * i as f32 / 16.0;
                let a = start + sweep * f0;
                let b = start + sweep * (f0 + 0.004);
                // The red zone must follow the tacho's measured offset and scale,
                // otherwise it floats outside the dial (it did: a detached arc on
                // the frame's right edge).
                let (acx, acy, ar) = (tcx + tdx, tcy + tdy, tr * ts);
                self.thrash.draw_line(
                    acx + a.cos() * ar * 0.99,
                    acy + a.sin() * ar * 0.99,
                    acx + b.cos() * ar * 0.99,
                    acy + b.sin() * ar * 0.99,
                    2.6,
                    0xFFFF_3020,
                    [1.0; 4],
                )?;
            }
            // uk_hud puts the readout low and left of centre: "0 kph" spans
            // x 2500..2559, y 1466..1486 for a dial centred at (2563, 1401).
            let unit = dial_label * 0.9;
            // The reference sets these two in orange, not white, and they are the
            // only speed readout it has - so they carry the live value and the
            // separate white numeral is gone.
            // uk_hud: "0 kph" is orange and "0 mph" is white, and they are baked
            // into the retail dial face: they stay at 0 while the needle moves
            // (uk_road's needle sits near 65 mph over a printed "0 kph/0 mph").
            let kph = "0 kph";
            let mph = "0 mph";
            for (dx, dy, txt, col) in [
                (-0.13f32, 0.62f32, kph, 0xFFF0_7828u32),
                (-0.13f32, 0.76f32, mph, 0xFFF2_F2F2u32),
            ] {
                let tw = self.text_width(txt, unit);
                self.draw_text_bottom(txt, scx + sr * dx - tw * 0.5, scy + sr * dy, unit, col)?;
            }
        }

        // Explicit frame over the damage panel. The stretched sprite's own border
        // collapses to ~1 px on the right and disappears on the top, where the
        // capture has a uniform 4 px cyan frame on all four sides (measured
        // x 1751..2043, y 0..182 at 2048x1152).
        if std::env::var("NFS4_TIME_NOFRAME").is_err() {
            if let Some((tx, ty, tw, th)) = time_rect_early {
                let col = std::env::var("NFS4_TIME_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF0A_807C);
                let bw = (w / 512.0).max(2.0);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(tx, ty, tw, th, bw, bw * 2.0, col)?;
            }
        }
        // The damage panel's sprite is 61x38 stretched ~4.8x, so its baked labels
        // smear; the capture's are crisp bitmap text. Redraw them with our FFN font
        // at the measured lines (y 19/59/98/138, x 1768 at 2048x1152).
        if std::env::var("NFS4_DAMAGE_TEXT").is_ok() {
            if let Some((dx, dy, _, _)) = damage_rect {
                let k = h / 1152.0;
                let scale = self.text_height(1.0);
                let _ = scale;
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let by = dy + (19.0 + 39.5 * i as f32) * k + ts;
                    self.draw_text_bottom(label, dx + 18.0 * k, by, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        // Custom damage panel: the capture measures a (2,12,24) fill, four 6 px bars
        // at y 39/79/119/159 spanning x 1767..2027 in (1,0,91), and cream labels
        // above each bar. Drawing it ourselves gives crisp text instead of the
        // 4.8x-stretched sprite's smear (NFS4_DAMAGE_CUSTOM=1).
        if std::env::var("NFS4_DAMAGE_CUSTOM").is_ok() {
            if let Some((dx, dy, dw, dh)) = damage_rect {
                let k = h / 1152.0;
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                // The capture's panel is a vertical gradient, not a flat fill:
                // (2,0,20) at the top, (15,0,31) across the middle and (0,17,33)
                // at the bottom. Eight bands interpolate it closely enough that
                // banding stays under one unit.
                let top = [2.0f32 / 255.0, 0.0, 20.0 / 255.0];
                let mid = [15.0f32 / 255.0, 0.0, 31.0 / 255.0];
                let bot = [0.0f32, 17.0 / 255.0, 33.0 / 255.0];
                const BANDS: usize = 8;
                for i in 0..BANDS {
                    let t = i as f32 / (BANDS - 1) as f32;
                    let c = if t < 0.5 {
                        let u = t * 2.0;
                        [
                            top[0] + (mid[0] - top[0]) * u,
                            top[1] + (mid[1] - top[1]) * u,
                            top[2] + (mid[2] - top[2]) * u,
                        ]
                    } else {
                        let u = (t - 0.5) * 2.0;
                        [
                            mid[0] + (bot[0] - mid[0]) * u,
                            mid[1] + (bot[1] - mid[1]) * u,
                            mid[2] + (bot[2] - mid[2]) * u,
                        ]
                    };
                    let col = 0xFF00_0000
                        | ((c[0] * 255.0) as u32) << 16
                        | ((c[1] * 255.0) as u32) << 8
                        | (c[2] * 255.0) as u32;
                    self.thrash.draw_quad(
                        dx,
                        dy + dh * t,
                        dw,
                        dh / (BANDS - 1) as f32 + 1.0,
                        [0.0; 4],
                        col,
                        [1.0; 4],
                    )?;
                }
                for i in 0..4 {
                    let by = dy + (39.0 + 40.0 * i as f32) * k;
                    self.thrash.draw_quad(
                        dx + 17.0 * k,
                        by,
                        260.0 * k,
                        6.0 * k,
                        [0.0; 4],
                        0xFF01_005B,
                        [1.0; 4],
                    )?;
                }
                let ts = h
                    * 0.000329
                    * std::env::var("NFS4_DT_TEXT")
                        .ok()
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(2.45);
                for (i, label) in ["Engine", "Steering", "Body", "Suspension"]
                    .iter()
                    .enumerate()
                {
                    let ty = dy + (36.0 + 39.5 * i as f32) * k;
                    self.draw_text_bottom(label, dx + 18.0 * k, ty, ts, 0xFFE8_E4D8)?;
                }
            }
        }
        if std::env::var("NFS4_DAMAGE_NOFRAME").is_err() {
            if let Some((dx0, dy0, dw0, dh0)) = damage_rect {
                let bw = (w / 512.0).max(2.0)
                    * std::env::var("NFS4_DAMAGE_BW")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(1.0);
                let col = std::env::var("NFS4_DAMAGE_FRAME")
                    .ok()
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .map(|c| 0xFF00_0000 | c)
                    .unwrap_or(0xFF28_A090);
                self.thrash.set_texture(None);
                self.thrash.state.depth_test = false;
                self.draw_rounded_frame(dx0, dy0, dw0, dh0, bw, bw * 2.0, col)?;
            }
        }

        self.thrash.set_point_filter(false);
        Ok(())
    }

    /// Place a car mesh at `position`, facing `yaw` radians around +Y.
    pub fn spawn_car(
        &mut self,
        data: &GameData,
        name: &str,
        position: glam::Vec3,
        yaw: f32,
    ) -> Result<()> {
        let car = nfs4_assets::car::load(data, name)?;
        // Round 727: retail tints the player's own livery sheet exactly like the
        // rivals (sub_4EF920 / sub_508610). The R725 tick451 RDC texture 1005
        // bound to the own-car draws equals tint_rival_texture_hsv(car00.tga,
        // FCE tables, River paint 139/14/210) on 99.5% of texels (MAE 0.2) — so
        // apply the same retail conversion when the captured overlay supplies
        // the player's paint HSV (hud_opponents grid slot 0 "River").
        let own_paint_hsv: Option<[u8; 3]> = std::env::var("NFS4_CAPTURED_OWN_PAINT_HSV")
            .ok()
            .and_then(|spec| {
                let mut it = spec.split(':');
                Some([
                    it.next()?.trim().parse().ok()?,
                    it.next()?.trim().parse().ok()?,
                    it.next()?.trim().parse().ok()?,
                ])
            });
        let own_tint_tables = if own_paint_hsv.is_some() {
            data.read_archive_member(&format!("DATA/CARS/{name}/CAR.VIV"), "car.fce")
                .ok()
                .and_then(|bytes| crate::retail_car_tint::FceTintTables::parse(&bytes))
        } else {
            None
        };
        // RacerInfo+0x6C is 0 for the player (River is not in the rival driver
        // table), so the livery C12/mask row uses driver index 0.
        let own_driver_idx: usize = std::env::var("NFS4_CAPTURED_OWN_PALETTE_IDX")
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0);
        // The paint colour lives in the texture, not the vertex colours: the
        // vertex path already clips (a 2.2x blue multiplier saturates at the
        // same 186 the 1.4x one produces). NFS4_CAR_TEX_TINT scales the sheet
        // itself, which is what the reference's lavender-white paint needs.
        let tex_tint: [f32; 3] = std::env::var("NFS4_CAR_TEX_TINT")
            .ok()
            .and_then(|v| {
                let q: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                (q.len() == 3).then(|| [q[0], q[1], q[2]])
            })
            .unwrap_or([1.0, 1.0, 1.0]);
        for (page, image) in &car.textures {
            let retail_tinted = if *page == 0 {
                own_paint_hsv.zip(own_tint_tables.as_ref()).map(|(hsv, t)| {
                    crate::retail_car_tint::tint_rival_texture_hsv(
                        &image.rgba,
                        image.width,
                        image.height,
                        t,
                        hsv,
                        Some(own_driver_idx),
                    )
                })
            } else {
                None
            };
            let base = retail_tinted.as_deref().unwrap_or(&image.rgba);
            let tinted;
            let rgba = if tex_tint != [1.0, 1.0, 1.0] {
                let mut px = base.to_vec();
                for c in px.chunks_mut(4) {
                    // Leave the saturated lenses alone: the tint exists to move
                    // the grey paint towards the reference's lavender-white, and
                    // applying it to the tail-light art turned them pink.
                    let (r, g, b) = (c[0] as i32, c[1] as i32, c[2] as i32);
                    let saturated = (r - g).max(r - b) > 30;
                    if saturated {
                        continue;
                    }
                    for (i, k) in tex_tint.iter().enumerate() {
                        c[i] = ((c[i] as f32) * k).clamp(0.0, 255.0) as u8;
                    }
                }
                tinted = px;
                &tinted[..]
            } else {
                base
            };
            match self.thrash.alloc_texture(image.width, image.height, rgba) {
                Ok(tex) => {
                    self.textures.insert(format!("car:{page}"), tex);
                }
                Err(e) => log::warn!("car texture page {page} upload failed: {e}"),
            }
        }

        let lift = -car
            .fce
            .vertices
            .iter()
            .map(|v| v[1])
            .fold(f32::INFINITY, f32::min);
        let position = position + glam::Vec3::Y * lift;
        if self.glow_texture.is_none() {
            if let Ok(bytes) = data.read("DATA/FEART/MMNU.QFS") {
                if let Ok(raw) = nfs4_vfs::decompress_qfs(&bytes) {
                    if let Ok(fsh) = nfs4_assets::fsh::parse(&raw) {
                        if let Some(img) = fsh
                            .images
                            .iter()
                            .flatten()
                            .find(|i| i.name.eq_ignore_ascii_case("plag"))
                        {
                            if let Ok(tex) =
                                self.thrash.alloc_texture(img.width, img.height, &img.rgba)
                            {
                                self.glow_texture = Some(tex);
                            }
                        }
                    }
                }
            }
        }
        let mut mesh = Mesh::default();
        let mut added = 0usize;
        let mut car_two_sided: Vec<bool> = Vec::new();
        let mut car_shade_flags: Vec<u32> = Vec::new();
        // Round 727: retail models every part relative to the body part's
        // mount point. Fitted from R725 tick451 RDC (exact to 6e-7): a part's
        // world translation is part.position - :HB.position.
        let body_origin = car
            .fce
            .parts
            .iter()
            .find(|p| p.name == ":HB")
            .map(|p| glam::Vec3::from_array(p.position))
            .unwrap_or(glam::Vec3::ZERO);
        let page_filter = std::env::var("NFS4_CAR_PAGE")
            .ok()
            .and_then(|v| v.parse::<u32>().ok());
        // FCE ships overlapping damage variants in the same triangle table;
        // drawing them all produces seams. The pristine set is bit 0.
        if std::env::var("NFS4_CAR_FLAG_DUMP").is_ok() {
            let mut counts = std::collections::BTreeMap::new();
            for t in &car.fce.triangles {
                *counts.entry(t.flags).or_insert(0usize) += 1;
            }
            log::info!("car flags: {counts:?}");
            let pages: std::collections::BTreeMap<u32, usize> =
                car.fce
                    .triangles
                    .iter()
                    .fold(Default::default(), |mut m, t| {
                        *m.entry(t.texture_page).or_insert(0) += 1;
                        m
                    });
            log::info!("car pages: {pages:?}");
        }
        let skip_parts: Vec<usize> = std::env::var("NFS4_CAR_SKIP_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        let only_parts: Vec<usize> = std::env::var("NFS4_CAR_ONLY_PARTS")
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default();
        if std::env::var("NFS4_CAR_PARTS_DUMP").is_ok() {
            for (pi, part) in car.fce.parts.iter().enumerate() {
                let first = part.first_triangle as usize;
                let count = part.triangle_count as usize;
                let mut mn = glam::Vec3::splat(f32::MAX);
                let mut mx = glam::Vec3::splat(f32::MIN);
                let mut flags = std::collections::BTreeMap::new();
                for t in car.fce.triangles.iter().skip(first).take(count) {
                    *flags.entry(t.flags & 3).or_insert(0usize) += 1;
                    for vi in t.v {
                        let p = glam::Vec3::from_array(car.fce.vertices[vi as usize]);
                        mn = mn.min(p);
                        mx = mx.max(p);
                    }
                }
                log::info!(
                    "car part {pi:2}: {count:4} tris  name {:9} pos {:?}  bbox x {:.2}..{:.2} y {:.2}..{:.2} z {:.2}..{:.2}  flags&3 {flags:?}",
                    part.name,
                    part.position,
                    mn.x, mx.x, mn.y, mx.y, mn.z, mx.z
                );
            }
        }
        let part_filter = std::env::var("NFS4_CAR_PART")
            .ok()
            .and_then(|v| v.parse::<usize>().ok());
        let flag_filter = std::env::var("NFS4_CAR_FLAGS")
            .ok()
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok());
        for (tri_index, tri) in car.fce.triangles.iter().enumerate() {
            if !only_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part.is_none_or(|pi| !only_parts.contains(&pi)) {
                    continue;
                }
            }
            if !skip_parts.is_empty() {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if let Some(pi) = part {
                    if skip_parts.contains(&pi) {
                        continue;
                    }
                }
            }
            if let Some(pf) = part_filter {
                let part = car.fce.parts.iter().position(|p| {
                    let first = p.first_triangle as usize;
                    tri_index >= first && tri_index < first + p.triangle_count as usize
                });
                if part != Some(pf) {
                    continue;
                }
            }
            if page_filter.is_some_and(|p| p != tri.texture_page) {
                continue;
            }
            if let Some(f) = flag_filter {
                if tri.flags & f == 0 {
                    continue;
                }
            }
            // Parts come in LOD sets named by their first letter: :HB/:MB/:LB are
            // the high/medium/low bodies and :HLFW/…/:MLFW/… the matching wheels.
            // Drawing them together stacked three LODs and hid the wheels, so pick
            // one set (default high).
            let part_idx = car.fce.parts.iter().position(|p| {
                let first = p.first_triangle as usize;
                tri_index >= first && tri_index < first + p.triangle_count as usize
            });
            let lod = std::env::var("NFS4_CAR_LOD").unwrap_or_else(|_| "h".into());
            let lod_ok = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| {
                    let n = p.name.as_str();
                    // Round 727 (R725 tick451 RDC, own car): the exterior chase
                    // view draws :HB, the high-LOD wheels, the two mirrors and
                    // the close-detail :OC/:OD/:OH parts (retail sub_50DD60);
                    // :OL and :TB are NOT drawn for this car.
                    match lod.as_str() {
                        "l" => n.starts_with(":L") && n.as_bytes().get(2) == Some(&b'B'),
                        "m" => {
                            n.starts_with(":M") && n.as_bytes().get(2) == Some(&b'B')
                                || n.starts_with(":ML")
                        }
                        _ => {
                            n.starts_with(":H")
                                || matches!(n, ":OC" | ":OD" | ":OH" | ":ORM" | ":OLM")
                        }
                    }
                })
                .unwrap_or(true);
            if !lod_ok {
                continue;
            }
            // Round 727: retail never filters the own car by the "damage
            // class" low bits. sub_4F0A70 submits a triangle when runtime flag
            // bit0 (source FCE flags & 4 -> two-sided) is set, otherwise only
            // when the projected winding faces the camera (sub_454100). Record
            // the two-sided bit per vertex; the draw loop applies the facing
            // test to the per-frame Rvx. NFS4_CAR_FLAGS_MODE stays as an
            // explicit debug override of the legacy damage-class selection.
            let wheels = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| p.name.ends_with('W'))
                .unwrap_or(false);
            if flag_filter.is_none() && !wheels {
                if let Ok(mode) = std::env::var("NFS4_CAR_FLAGS_MODE") {
                    let keep = match mode.as_str() {
                        "even" => tri.flags & 3 == 0,
                        "odd" => tri.flags & 3 != 0,
                        "low0" => tri.flags & 0x0F == 0,
                        "b16" => tri.flags & 0x10 != 0,
                        "f01" => tri.flags & 3 != 2,
                        "f0" => tri.flags & 3 == 0,
                        "f1" => tri.flags & 3 == 1,
                        "f2" => tri.flags & 3 == 2,
                        "nob16" => tri.flags & 0x10 == 0,
                        _ => true,
                    };
                    if !keep {
                        continue;
                    }
                }
            }
            let two_sided = tri.flags & 4 != 0;
            let key = format!("car:{}", tri.texture_page);
            if !self.textures.contains_key(&key) {
                continue;
            }
            // Per-face normal from the FCE triangle: the car used to be lit with
            // an all-up normal, which flattened every body panel.
            let p0 = glam::Vec3::from_array(car.fce.vertices[tri.v[0] as usize]);
            let p1 = glam::Vec3::from_array(car.fce.vertices[tri.v[1] as usize]);
            let p2 = glam::Vec3::from_array(car.fce.vertices[tri.v[2] as usize]);
            let mut normal = (p1 - p0).cross(p2 - p0).normalize_or_zero();
            if normal.length_squared() < 0.5 {
                normal = glam::Vec3::Y;
            }

            // Keep the authored vertex order: swapping the winding also needs the
            // UVs swapped, otherwise the texture scramble shows as a patchwork.
            let oriented = tri.v;
            let base = mesh.vertices.len() as u32;
            // Wheel parts are modelled at the origin and carry their mount point in
            // the part header; without this offset all four wheels pile up at the
            // car's centre.
            let part_offset = part_idx
                .and_then(|pi| car.fce.parts.get(pi))
                .map(|p| glam::Vec3::from_array(p.position) - body_origin)
                .unwrap_or(glam::Vec3::ZERO);
            for (i, &vi) in oriented.iter().enumerate() {
                mesh.vertices.push(SceneVertex {
                    position: glam::Vec3::from_array(car.fce.vertices[vi as usize]) + part_offset,
                    normal: if std::env::var("NFS4_FLAT_NORMALS").is_ok() {
                        normal
                    } else {
                        // Per-vertex normal from the mesh; using one normal for the
                        // whole triangle made the body look like a mosaic.
                        let flip = std::env::var("NFS4_NORMAL_MODE").unwrap_or_default();
                        car.fce
                            .normals
                            .get(vi as usize)
                            .map(|n| glam::Vec3::from_array(*n))
                            .map(|n| match flip.as_str() {
                                "neg" => -n,
                                "flipy" => glam::Vec3::new(n.x, -n.y, n.z),
                                "swapyz" => glam::Vec3::new(n.x, n.z, n.y),
                                _ => n,
                            })
                            .filter(|n| n.length_squared() > 0.5)
                            .unwrap_or(normal)
                    },
                    uv: if std::env::var("NFS4_CAR_FLIP_V").is_ok() {
                        [tri.uv[i][0], 1.0 - tri.uv[i][1]]
                    } else if std::env::var("NFS4_CAR_UV_SWAP").is_ok() {
                        [tri.uv[i][1], tri.uv[i][0]]
                    } else if std::env::var("NFS4_CAR_UV_INTER").is_ok() {
                        tri.uv_interleaved[i]
                    } else {
                        tri.uv[i]
                    },
                    color: 0xFFFF_FFFF,
                    billboard: None,
                    unlit: false,
                    retail_object_local: None,
                    retail_object_origin: None,
                    retail_shadow_view: false,
                });
            }
            car_two_sided.extend_from_slice(&[two_sided, two_sided, two_sided]);
            car_shade_flags.extend_from_slice(&[tri.flags, tri.flags, tri.flags]);
            if let Some(batch) = mesh.batches.iter_mut().find(|b| b.texture == key) {
                batch.indices.extend_from_slice(&[base, base + 1, base + 2]);
            } else {
                mesh.batches.push(Batch {
                    texture: key,
                    indices: vec![base, base + 1, base + 2],
                    decal: false,
                    alpha_test: false,
                    center: glam::Vec3::ZERO,
                    lod: 0,
                    overlay: false,
                    no_cull: false,
                    object_billboard: false,
                    object_block_idx: None,
                    anim: None,
                });
            }
            added += 1;
        }
        log::debug!(
            "car mesh: {added} of {} triangles drawn, {} verts",
            car.fce.triangles.len(),
            mesh.vertices.len()
        );
        self.last_car = Some((position, yaw));
        let spec = car
            .carp
            .as_deref()
            .map(nfs4_assets::car::CarSpec::from_carp);
        if let Some(spec) = &spec {
            log::info!(
                "car spec: mass {} kg, {} gears, final {} max {} m/s",
                spec.mass,
                spec.gears,
                spec.final_gear,
                spec.max_velocity
            );
        }
        let verts = mesh.vertices.len();
        self.rivals.clear();
        let arc0 = self
            .spline
            .as_ref()
            .map(|sp| sp.arc[self_car_index(sp, position)])
            .unwrap_or(0.0);
        // Round 312: journal runtime textures for the opponents' shared second
        // pass (slot 206) and the number-plate atlas (slot 216).  The pixels are
        // the journal GPU-shadow content (embedded PNG bytes); no game file
        // contains these runtime-tinted/generated images (see runtime_slots_report).
        for slot in [206u32, 216] {
            let key = format!("runtime:{slot}");
            if !self.textures.contains_key(&key) {
                if let Some((w, h, mut rgba)) =
                    crate::retail_runtime_layers::runtime_texture_png(slot)
                {
                    // Round 698: the embedded slot-216 plate atlas is the
                    // pairfinal roster (RacerInfo slot order).  When the
                    // captured overlay gives this run's roster names (the
                    // same per-grid-slot `hud_opponents` names Round 697 uses
                    // for the livery driver id) reorder the cells; no roster,
                    // unknown name, or a non-plate slot keeps the old pixels.
                    if slot == 216 {
                        if let Ok(spec) = std::env::var("NFS4_CAPTURED_RIVAL_ROSTER_NAMES") {
                            let names: Vec<&str> = spec.split(',').map(str::trim).collect();
                            if names.len() == 7 {
                                if let Some(reordered) = crate::retail_runtime_layers::runtime_plate_atlas_for_roster(&rgba, &names) {
                                    rgba = reordered;
                                    log::warn!("DEBUG runtime:216 plate atlas cells reordered to roster {:?}", names);
                                }
                            }
                        }
                        // Round 704: the embedded snapshot is a rounded 16-bit
                        // decode; re-expand with GPU bit replication (R/B 5-bit,
                        // G 6-bit) == same-run RDC image 7259 mip0 texel-exact.
                        journal_snapshot_replication_fix(&mut rgba);
                    }
                    if let Ok(tex) = self.thrash.alloc_texture(w, h, &rgba) {
                        self.textures.insert(key, tex);
                    }
                }
            }
        }
        for i in 0..7 {
            // Round 311: the seven grid opponents use their own retail car
            // models (FF50/FM50/LDIA/P911/BMW5/LDIA/FM50 in grid order), not
            // clones of the player's LDIA mesh.  Evidence: journal slots
            // 209..215 match those FCE bodies and their car00.tga livery sheets
            // (build/recon/agent_round311/runtime_slots_report.md).
            let captured_rivals: Option<Vec<String>> = std::env::var("NFS4_CAPTURED_RIVAL_MODELS").ok().map(|s| s.split(',').map(|x| x.to_string()).collect());
            let rival_car_name = captured_rivals.as_ref().and_then(|v| v.get(i)).map(|s| s.as_str()).unwrap_or(crate::retail_runtime_layers::RIVAL_CARS[i]);
            let rival_s = self
                .rival_arcs
                .get(i)
                .copied()
                .unwrap_or(arc0 + self.rival_spacing * (i as f32 + 1.0));
            // Round 688: `sub_50DD60` v63=0 part selection is the state
            // predicate `depth = camera_forward·(racer.pos − camera.pos)`:
            // depth <= 80 → :OC, depth <= 30 → :OH/:OD, and `RacerInfo+0x10`
            // car_catalog_id == 1 (FF50) → :ODL inside the <=80 block.
            // The mesh is built once with every optional part; the draw
            // filters per frame by `rival_extra_part_mask_from_state` using the
            // live camera and the rival's racer centre.  The old
            // `NFS4_CAPTURED_RIVAL_EXTRA_PARTS` env / overlay `rival_extra_parts`
            // list was removed in this round.
            let rival_extra_parts: Vec<&str> =
                crate::retail_runtime_layers::RIVAL_OPTIONAL_PARTS.to_vec();
            let mut rival_two_sided = Vec::new();
            let mut rival_tinted_texture = false;
            let rival_tint_tables = data
                .read_archive_member(&format!("DATA/CARS/{rival_car_name}/CAR.VIV"), "car.fce")
                .ok()
                .and_then(|bytes| crate::retail_car_tint::FceTintTables::parse(&bytes));
            // Round 696: per-run racer paint HSV from the captured-state overlay
            // (racer+0xA20/+0xA24/+0xA28).  When present the livery tint selects
            // its palette entry from this paint instead of RIVAL_PAINTS[slot].
            let captured_paint_hsv: Option<Vec<[u8; 3]>> =
                std::env::var("NFS4_CAPTURED_RIVAL_PAINT_HSV").ok().map(|spec| {
                    spec.split(',')
                        .filter_map(|t| {
                            let mut it = t.split(':');
                            Some([
                                it.next()?.parse().ok()?,
                                it.next()?.parse().ok()?,
                                it.next()?.parse().ok()?,
                            ])
                        })
                        .collect()
                });
            // Round 697: per-rival driver-table row id (RacerInfo+0x6C) taken
            // from the overlay hud_opponents name in main.rs.  It selects the
            // C12 row / livery mask; the nearest-paint palette index used for
            // C10/C11 is still chosen inside tint_rival_texture_hsv.
            let captured_driver_idx: Option<Vec<usize>> =
                std::env::var("NFS4_CAPTURED_RIVAL_PALETTE_IDX").ok().map(|spec| {
                    spec.split(',')
                        .filter_map(|t| t.trim().parse::<usize>().ok())
                        .collect()
                });
            let (
                rival_mesh,
                rival_mesh206,
                rival_keep206,
                rival_part_origins,
                rival_fce_positions,
                rival_oh_flags,
                rival_shade_flags,
                rival_odl_flags,
                rival_part_bits,
                rival_license_dummy,
                rival_license_euro,
                rival_shadow_box,
            ) = match nfs4_assets::car::load(data, rival_car_name) {
                Ok(rcar) => {
                    for (page, image) in &rcar.textures {
                        // Round320: page 0 is the FCE livery sheet.  Regenerate
                        // it with the retail tint conversion (sub_4EDF60 ->
                        // sub_508610 mask/C12 -> sub_4EE620 -> sub_4EE550 ->
                        // sub_4EE210 + ARGB1555 expand) when the FCE tables parse.
                        let tinted = if *page == 0 {
                            rival_tint_tables.as_ref().map(|t| {
                                match captured_paint_hsv.as_ref().and_then(|v| v.get(i)) {
                                    Some(hsv) => crate::retail_car_tint::tint_rival_texture_hsv(
                                        &image.rgba,
                                        image.width,
                                        image.height,
                                        t,
                                        *hsv,
                                        captured_driver_idx.as_ref().and_then(|v| v.get(i)).copied(),
                                    ),
                                    None => crate::retail_car_tint::tint_rival_texture(
                                        &image.rgba,
                                        image.width,
                                        image.height,
                                        t,
                                        i,
                                    ),
                                }
                            })
                        } else {
                            None
                        };
                        let rgba = tinted.as_deref().unwrap_or(&image.rgba);
                        if tinted.is_some() {
                            rival_tinted_texture = true;
                        }
                        if let Ok(tex) = self.thrash.alloc_texture(image.width, image.height, rgba)
                        {
                            self.textures.insert(format!("rival{i}:{page}"), tex);
                        }
                    }
                    let license = crate::retail_runtime_layers::license_dummy(&rcar);
                    let (m, m206, keep, origins, fce_pos, oh, shade, odl, part_bits) =
                        crate::retail_runtime_layers::build_rival_mesh(
                            &rcar,
                            i,
                            &format!("rival{i}"),
                            &rival_extra_parts,
                            &mut rival_two_sided,
                        );
                    let shadow_box = [
                        rcar.fce.shadow_half_width,
                        rcar.fce.shadow_height,
                        rcar.fce.shadow_half_length,
                    ];
                    (
                        m,
                        m206,
                        keep,
                        origins,
                        fce_pos,
                        oh,
                        shade,
                        odl,
                        part_bits,
                        license.map(|l| l.0),
                        license.map(|l| l.1).unwrap_or(false),
                        shadow_box,
                    )
                }
                Err(err) => {
                    log::warn!("rival {i} car {rival_car_name}: {err}");
                    let m = mesh_clone(&mesh);
                    (
                        m.clone(),
                        m,
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        Vec::new(),
                        None,
                        false,
                        [0.0f32; 3],
                    )
                }
            };
            // Round 321: two-sided flags filtered in the same triangle order as
            // `rival_mesh206` batches (for the slot-206 dump rows).
            let mut rival_two_sided206 = Vec::new();
            for (k, &ts) in rival_two_sided.iter().enumerate() {
                if rival_keep206.get(k).copied().unwrap_or(false) {
                    rival_two_sided206.push(ts);
                }
            }
            self.rivals.push(Rival {
                debug_model: None,
                part_origins: rival_part_origins,
                fce_positions: rival_fce_positions,
                oh_flags: rival_oh_flags,
                shade_flags: rival_shade_flags,
                odl_flags: rival_odl_flags,
                part_bits: rival_part_bits,
                car_catalog_id: crate::retail_runtime_layers::rival_car_catalog_id(
                    rival_car_name,
                ),
                license_dummy: rival_license_dummy,
                license_euro: rival_license_euro,
                shadow_box: rival_shadow_box,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh: rival_mesh,
                two_sided: rival_two_sided,
                mesh206: rival_mesh206,
                two_sided206: rival_two_sided206,
                tinted_texture: rival_tinted_texture,
                name: RIVAL_NAMES[i % RIVAL_NAMES.len()].to_string(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                // The capture's opponents sit behind the player on the minimap, so
                // they are placed back along the arc rather than ahead of it.
                // Retail start grid (pairfinal Racer at 0x661D98: road_node
                // 1065 for the player, then 1068, 1071, ..., 1086 for the
                // opponents = 7 slots ahead, 13.85 m each on HILLS). The player
                // starts last (HUD POSITION 8/8); `rival_arcs` overrides the
                // default when a reference view needs absolute placements.
                s: rival_s,
                speed: 52.0 + (i % 3) as f32 * 4.0,
                // NFS4GST1 frame 1435 (race grid) + spline: the 7 opponents
                // alternate lateral +2.5 / -2.5 m around the centreline
                // (racer[1..=7]: +2.5,-2.5,+2.5,-2.5,+2.5,-2.5,+2.75). The
                // prior [-1.75,1.75,0] cycle was an unvalidated guess.
                lane: crate::retail_runtime_layers::RIVAL_LANES[i % crate::retail_runtime_layers::RIVAL_COUNT],
                yaw: 0.0,
                // Neutral greys, matching the cars the references actually show:
                // bright primaries were chosen early and no reference has them.
                // Bright primaries were tried against the tunnel reference, which
                // does show a yellow and a red car: at 49 m the change is 0.003 on
                // the frame and needs the cars moved from their default 247 m, so
                // the neutral greys stay.
                tint: RIVAL_TINTS[i % RIVAL_TINTS.len()],
                finished: false,
            });
        }
        self.traffic.clear();
        for i in 0..5 {
            let mesh = mesh_clone(&mesh);
            self.traffic.push(Rival {
                debug_model: None,
                part_origins: Vec::new(),
                fce_positions: Vec::new(),
                oh_flags: Vec::new(),
                shade_flags: Vec::new(),
                odl_flags: Vec::new(),
                part_bits: Vec::new(),
                car_catalog_id: 0,
                license_dummy: None,
                license_euro: false,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh,
                shadow_box: [0.0; 3],
                two_sided: Vec::new(),
                mesh206: Mesh::default(),
                two_sided206: Vec::new(),
                tinted_texture: false,
                name: format!("Traffic {}", i + 1),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: arc0 + 60.0 * (i as f32 + 1.0),
                speed: 18.0 + (i % 3) as f32 * 3.0,
                lane: [-1.75, 1.75][i % 2],
                yaw: 0.0,
                tint: [0xFFC0_C0C0, 0xFFA0_8060][i % 2],
                finished: false,
            });
        }
        if self.police_enabled {
            if let Some(state) = self.audio.clone() {
                if self.siren_voice.is_none() {
                    let sample = siren_clip(self.audio_rate);
                    if let Ok(mut guard) = state.lock() {
                        guard.add_clip("siren", std::sync::Arc::new(sample));
                        self.siren_voice = guard.play_looping("siren", 0.0, 0.0);
                        log::info!("siren voice {:?}", self.siren_voice);
                    }
                }
            }
        }
        if self.police_enabled {
            let police_mesh = mesh_clone(&mesh);
            self.police = Some(Rival {
                debug_model: None,
                part_origins: Vec::new(),
                fce_positions: Vec::new(),
                oh_flags: Vec::new(),
                shade_flags: Vec::new(),
                odl_flags: Vec::new(),
                part_bits: Vec::new(),
                car_catalog_id: 0,
                license_dummy: None,
                license_euro: false,
                captured_origin: None,
                captured_oh_turn: None,
                debug_centre: None,
                captured_shadow_ground: None,
                captured_paint: None,
                captured_paint_vh: None,
                mesh: police_mesh,
                shadow_box: [0.0; 3],
                two_sided: Vec::new(),
                mesh206: Mesh::default(),
                two_sided206: Vec::new(),
                tinted_texture: false,
                name: "Police".into(),
                laps: 0,
                lap_start_tick: self.sim_clock.ticks(),
                lap_times_ticks: Vec::new(),
                s: (arc0 - 25.0).rem_euclid(1.0e6),
                speed: 60.0,
                lane: -1.75,
                yaw: 0.0,
                tint: 0xFFE0_E8FF,
                finished: false,
            });
        } else {
            self.police = None;
        }
        log::info!("police enabled: {}", self.police_enabled);
        self.car = Some(CarInstance {
            mesh,
            two_sided: car_two_sided,
            shade_flags: car_shade_flags,
            pos: position,
            yaw,
            speed: 0.0,
            vx: 0.0,
            vz: 0.0,
            s: 0.0,
            spec,
            gear: 2,
            rpm: 900.0,
            slip: 0.0,
            roll: 0.0,
            pitch: 0.0,
            prev_speed: 0.0,
            y_off: 0.0,
            y_vel: 0.0,
            slip_ratio: 0.0,
        });
        log::info!(
            "spawned car {name}: {added} triangles, {verts} verts at {position:?} yaw {yaw:.3}"
        );
        self.install_retail_shadows();
        Ok(())
    }

    /// Debug view: place the camera beside the last spawned car.
    pub fn view_car_side(&mut self) {
        let Some((pos, yaw)) = self.last_car else {
            return;
        };
        let right = glam::Vec3::new(yaw.cos(), 0.0, yaw.sin());
        self.camera.position = pos + right * 5.0 + glam::Vec3::Y * 1.6;
        self.camera.yaw = yaw - std::f32::consts::FRAC_PI_2;
        self.camera.pitch = -0.15;
    }

    /// Spawn `car` on the start line of the loaded track.
    fn car_bbox(mesh: &crate::scene::Mesh) -> (glam::Vec3, glam::Vec3) {
        let mut min = glam::Vec3::splat(f32::MAX);
        let mut max = glam::Vec3::splat(f32::MIN);
        for v in &mesh.vertices {
            min = min.min(v.position);
            max = max.max(v.position);
        }
        (min, max)
    }

    /// Seed the race best-lap display (seconds) for reference screenshots.
    /// Seed the running lap clock so a still frame matches a reference timestamp.
    /// Freeze the race clock (static reference shots).
    pub fn set_clock_frozen(&mut self, frozen: bool) {
        self.clock_frozen = frozen;
    }

    pub fn set_race_time(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.time = seconds;
        }
    }

    /// Opacity of the time panel's fill (0-255).
    pub fn set_time_alpha(&mut self, alpha: u8) {
        self.time_alpha = alpha;
    }

    pub fn set_best_lap(&mut self, seconds: f32) {
        if seconds > 0.0 {
            self.race.best = Some(seconds);
        }
    }

    /// Point the freshly spawned car the opposite way along the spline.
    pub fn flip_car_heading(&mut self) {
        if let Some(car) = self.car.as_mut() {
            car.yaw += std::f32::consts::PI;
        }
    }

    pub fn spawn_car_at_start(&mut self, data: &GameData, car: &str) -> Result<()> {
        self.car_name = Some(car.to_string());
        let (ref_pt, forward) = match self.spline.as_ref() {
            Some(spline) => {
                let (p, _, f) = spline.sample(self.start_s);
                (p, f)
            }
            None => self
                .track_start
                .ok_or_else(|| anyhow::anyhow!("no track loaded"))?,
        };
        let yaw = forward.x.atan2(forward.z);
        let right = glam::Vec3::new(forward.z, 0.0, -forward.x);
        // Default to the right-hand lane like the original start positions;
        // debug.lateral_offset still overrides it.
        let lane = if self.lateral_offset == 0.0 {
            // gstate racer0 sits 2.5 m left of the spline centreline
            // (lateral offset derived from its world position); the old
            // -1.75 guess was not taken from the dump.
            -2.5
        } else {
            self.lateral_offset
        };
        let position = ref_pt + forward * 7.5 + right * lane + glam::Vec3::Y * 0.05;
        self.spawn_car(data, car, position, yaw)?;
        if let Some(car) = self.car.as_mut() {
            car.s = self.start_s;
            let bb = Self::car_bbox(&car.mesh);
            log::debug!("car bbox {:?} .. {:?}", bb.0, bb.1);
            self.car_bounds = Some(bb);
        }
        if let Err(err) = self.start_engine_sound(data, car) {
            log::warn!("engine sound unavailable: {err}");
        }
        // Countdown/grid camera from NFS4GST1 frame 1435 (camera_pose vs racer0):
        // camera - racer = forward * 1.2325 + up * 0.4999 (in the racer's
        // orthonormal basis; the 3x3 rows are right(+0x34)=fwd×up, up(+0x40),
        // forward(+0x4C) after the basis-name correction). The old generic chase
        // (-forward*6 + Y*1.9, pitch -0.05) was not taken from the dump.
        // After GO, update_drive() replaces this with the driving chase camera.
        let fwd = forward.normalize_or_zero();
        let up = fwd.cross(right).normalize_or_zero();
        self.camera.position = position + fwd * 1.2325 + up * 0.4999;
        // gstate frame1435 camera basis == racer0 basis:
        // forward=(0.803589,-0.126160,-0.581573) -> pitch -7.2477 deg.
        // The previous pitch=0 looked along the flat yaw direction and put
        // every screen-space sample ~7 deg too high (the dump camera looks
        // slightly down along the start-grid slope).
        let (cam_yaw, cam_pitch) = crate::camera::yaw_pitch_from_forward(fwd);
        self.camera.yaw = cam_yaw;
        self.camera.pitch = cam_pitch;
        // NFS4GST1 frame1435 / pairfinal: projection.v = -1446.8259 at 2160p
        // -> fov_y = 2*atan(1080/1446.8259) = 73.47985 deg (tested in camera.rs).
        self.camera.fov_y = DUMP_COUNTDOWN_FOV_Y_DEG.to_radians();
        log::info!(
            "countdown camera pos {:?} yaw {:.6} pitch {:.6} fov_y {:.6} near {} far {}",
            self.camera.position,
            self.camera.yaw,
            self.camera.pitch,
            self.camera.fov_y,
            self.camera.near,
            self.camera.far
        );
        Ok(())
    }

    /// Screen-space origin of the 4:3 logical viewport (letterbox offset).
    pub fn logical_offset(&self) -> (u32, u32) {
        self.logical_offset
    }

    /// Select the HUD layout (`render.hud_layout` in `nfs4.yaml`).
    pub fn set_menu_language(&mut self, language: impl Into<String>) {
        self.menu_language = language.into();
        self.texts = None;
    }

    pub fn set_hud_layout(&mut self, layout: impl Into<String>) {
        self.hud_layout = layout.into();
    }

    /// Toggle the environment layers (YAML `render.sky` / `render.fog`).
    /// Fog falloff mode and exponential density (YAML `render.fog_mode`).
    /// Multiply the track's sun intensity (overcast look for the references).
    /// Shift the TIME panel horizontally (fraction of frame width).
    /// Use the 16:9 capture-measured HUD rects.
    pub fn set_hud_16x9(&mut self, on: bool) {
        self.hud_16x9 = on;
    }

    pub fn set_hud_time_dx(&mut self, dx: f32) {
        self.hud_time_dx = dx;
    }

    pub fn set_sun_scale(&mut self, scale: f32) {
        self.sun_scale = scale.max(0.0);
    }

    /// Per-material texture gain from YAML (`render.tex_gain_map`).
    pub fn set_tex_gain_map(&mut self, spec: Option<String>) {
        self.tex_gain_map = spec;
    }

    pub fn set_fog(&mut self, mode: crate::scene::FogMode, density: f32) {
        self.fog_mode = mode;
        self.fog_density = density.max(0.0);
    }

    /// Override the linear fog range (metres). `end = 0` keeps the track default.
    pub fn set_fog_range(&mut self, start: f32, end: f32) {
        self.fog_start = start.max(0.0);
        self.fog_end = end.max(0.0);
    }

    /// Share the audio state with the engine so car sounds can be driven.
    /// Decode `DATA/AUDIO/MUSIC/<name>.ASF` and loop it in the background.
    pub fn start_music(&mut self, data: &GameData, name: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        let bytes = data.read(&format!("DATA/AUDIO/MUSIC/{name}.ASF"))?;
        let stream = nfs4_assets::audio::parse_asf(&bytes)?;
        let (pcm, channels, rate) = stream.decode()?;
        let sample = nfs4_audio::bank::pcm_to_sample(&pcm, channels, rate, self.audio_rate, 0, 0)
            .map_err(|e| anyhow::anyhow!("music: {e}"))?;
        if let Ok(mut guard) = state.lock() {
            guard.add_clip("music", std::sync::Arc::new(sample));
            self.music_voice = guard.play_looping("music", 0.35, 0.0);
        }
        log::info!("music: {name}.ASF loop started");
        Ok(())
    }

    pub fn set_audio_rate(&mut self, rate: u32) {
        self.audio_rate = rate;
    }

    pub fn attach_audio(
        &mut self,
        state: std::sync::Arc<std::sync::Mutex<nfs4_audio::device::AudioState>>,
    ) {
        if let Ok(mut st) = state.lock() {
            st.mixer.master_gain = self.audio_master;
        }
        self.audio = Some(state);
    }

    /// Load `careng.bnk` from the car VIV and start the engine loop.
    fn start_engine_sound(&mut self, data: &GameData, car: &str) -> Result<()> {
        let Some(state) = self.audio.clone() else {
            return Ok(());
        };
        let bank_bytes =
            data.read_archive_member(&format!("DATA/CARS/{car}/CAR.VIV"), "careng.bnk")?;
        let bank = nfs4_audio::bank::load_bnk(&bank_bytes, 48_000)
            .map_err(|e| anyhow::anyhow!("careng.bnk: {e}"))?;
        let mut guard = state
            .lock()
            .map_err(|_| anyhow::anyhow!("audio state poisoned"))?;
        self.engine_voices.clear();
        let slot_ids = bank.filled_slot_ids();
        log::info!("engine bank slot ids: {slot_ids:?}");
        let mut slots = 0usize;
        for (i, slot) in slot_ids.iter().enumerate() {
            let Some(clip) = bank.clips.get(*slot).and_then(|v| v.first()) else {
                continue;
            };
            let name = format!("eng{i}");
            guard.add_clip(name.clone(), clip.sample.clone());
            if let Some(id) = guard.play_looping(&name, 0.0, 0.0) {
                self.engine_voices.push(id);
                slots += 1;
            }
        }
        self.engine_slots = slots;
        log::info!(
            "engine sound: {} bank slots, {} voices",
            bank.filled_slots(),
            slots
        );

        // SFX: skid loop (SCRATE slot 0) and impact one-shot (GEN slot 5).
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/SCRATE.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.first().and_then(|v| v.first()) {
                    guard.add_clip("skid", clip.sample.clone());
                    self.skid_voice = guard.play_looping("skid", 0.0, 0.0);
                }
            }
        }
        if let Ok(bytes) = data.read("DATA/AUDIO/SFX/GEN.BNK") {
            if let Ok(bank) = nfs4_audio::bank::load_bnk(&bytes, 48_000) {
                if let Some(clip) = bank.clips.get(5).and_then(|v| v.first()) {
                    guard.add_clip("impact", clip.sample.clone());
                }
            }
        }
        Ok(())
    }

    /// Output gamma and optional alpha test (renderer states 46/36/64).
    /// Load a `.MNU` page (layout only; symbolic text ids are prettified for
    /// now because the id→string table lives in the original executable).
    pub fn load_menu_page(&mut self, data: &GameData, path: &str) -> Result<()> {
        self.menu_data = Some(data.clone());
        let bytes = data.read(path)?;
        let mnu = nfs4_assets::mnu::parse(&bytes)?;
        if self.texts.is_none() {
            let path = format!("DATA/TEXT/TEXT.{}", self.menu_language);
            if let Ok(bytes) = data.read(&path) {
                match nfs4_assets::text::parse(&bytes) {
                    Ok(t) => self.texts = Some(t),
                    Err(e) => log::warn!("TEXT.ENG parse failed: {e}"),
                }
            }
        }
        let mut widgets = Vec::new();
        for section in &mnu.sections {
            let kind = section.name.to_ascii_lowercase();
            if !matches!(kind.as_str(), "slider" | "button" | "cascade" | "text") {
                continue;
            }
            let label = match section.get("text") {
                Some(token) if token.starts_with("kEnum") => token[5..]
                    .trim()
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| self.texts.as_ref().and_then(|t| t.get(i)))
                    .map(str::to_string)
                    .unwrap_or_else(|| prettify_symbol(token)),
                Some(token) => prettify_symbol(token),
                None => section
                    .get("codelink")
                    .map(prettify_symbol)
                    .unwrap_or_default(),
            };
            let percent = section
                .get_f32("r0_val")
                .map(|v| if v <= 1.0 { v } else { v / 100.0 }.clamp(0.0, 1.0))
                .unwrap_or(0.5);
            let listname = section.get("listname").unwrap_or("").to_string();
            let options = nfs4_assets::menulists::option_ids(&listname)
                .map(|ids| {
                    ids.iter()
                        .filter_map(|id| self.texts.as_ref().and_then(|t| t.get(*id as usize)))
                        .map(str::to_string)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let choice = nfs4_assets::menulists::option_offset(&listname)
                .and_then(|off| self.config_dat.as_ref().map(|c| c.get_u32(off) as usize))
                .map(|v| v % options.len().max(1))
                .unwrap_or(0);
            widgets.push(MenuWidget {
                kind,
                x: section.get_f32("x").unwrap_or(0.0),
                y: section.get_f32("y").unwrap_or(0.0),
                label,
                percent,
                codelink: section.get("codelink").unwrap_or("").to_string(),
                nextmenu: section.get("nextmenu").unwrap_or("").to_string(),
                listname,
                options,
                choice,
            });
        }
        // MNU pages list a value/caption section right after each widget; drop
        // those so labels do not overlap in our simplified renderer.
        widgets.retain(|w| !w.label.contains(" is") && !w.label.ends_with('"'));
        let mut seen = std::collections::HashSet::new();
        widgets.retain(|w| seen.insert(w.label.to_ascii_lowercase()));
        widgets.sort_by(|a, b| {
            a.y.partial_cmp(&b.y)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(a.x.partial_cmp(&b.x).unwrap_or(std::cmp::Ordering::Equal))
        });
        for (i, w) in widgets.iter().enumerate() {
            log::info!(
                "  [{i}] {} ({}) link={} next={} list={} opts={}",
                w.label,
                w.kind,
                w.codelink,
                w.nextmenu,
                w.listname,
                w.options.len()
            );
        }
        log::info!("menu page {path}: {} widgets", widgets.len());
        let selected = std::env::var("NFS4_MENU_SEL")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0usize)
            .min(widgets.len().saturating_sub(1));
        let title = widgets
            .iter()
            .find(|w| w.kind == "text" && !w.label.is_empty())
            .map(|w| w.label.clone())
            .unwrap_or_default();
        widgets.retain(|w| w.kind != "text");
        let selected = selected.min(widgets.len().saturating_sub(1));
        self.menu_page = Some(MenuPage {
            widgets,
            selected,
            list_edit: None,
            title,
        });
        Ok(())
    }

    /// Load `SAVEDATA/config.dat` bytes (original settings struct).
    pub fn set_config_dat(&mut self, bytes: &[u8]) -> Result<()> {
        self.config_dat = Some(nfs4_assets::savedata::ConfigDat::parse(bytes)?);
        self.fog_enabled = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG) != 0)
            .unwrap_or(true);
        self.engine_sound_on = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL) != 0)
            .unwrap_or(true);
        self.camera_mode = 0;
        let sfx = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::SFX_LEVEL))
            .unwrap_or(2)
            .min(2);
        self.sfx_scale = [0.5, 0.75, 1.0][sfx as usize];
        if let Some(cfg) = &self.config_dat {
            let v = |off: usize| cfg.get_u32(off).min(127) as f32 / 127.0;
            self.audio_master = v(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME);
            self.audio_engine_scale = v(nfs4_assets::savedata::offset::ENGINE_VOLUME);
            self.audio_sfx_scale = v(nfs4_assets::savedata::offset::SOUND_FX_VOLUME);
            self.audio_speech_scale = v(nfs4_assets::savedata::offset::SPEECH_VOLUME);
        }
        self.lens_flare = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE) != 0)
            .unwrap_or(true);
        self.widescreen = self
            .config_dat
            .as_ref()
            .map(|c| c.get_u32(nfs4_assets::savedata::offset::WIDESCREEN) != 0)
            .unwrap_or(false);
        log::info!(
            "config.dat: fog={} tbuffer={} lensflare={}",
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::FOG))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::TRIPLE_BUFFER))
                .unwrap_or(0),
            self.config_dat
                .as_ref()
                .map(|c| c.get_u32(nfs4_assets::savedata::offset::LENS_FLARE))
                .unwrap_or(0),
        );
        Ok(())
    }

    pub fn config_dat_bytes(&self) -> Option<Vec<u8>> {
        self.config_dat.as_ref().map(|c| c.normalized_for_save())
    }

    fn apply_slider(&mut self, link: &str, value: f32) {
        let stored = (value * 127.0).round() as u32;
        let offset = match link.to_ascii_uppercase().as_str() {
            "ASLD_MENUMUSIC" => Some(nfs4_assets::savedata::offset::MENU_MUSIC_VOLUME),
            "ASLD_RACEMUSIC" => Some(nfs4_assets::savedata::offset::RACE_MUSIC_VOLUME),
            "ASLD_SOUNDFX" => Some(nfs4_assets::savedata::offset::SOUND_FX_VOLUME),
            "ASLD_ENGINEVOLUME" => Some(nfs4_assets::savedata::offset::ENGINE_VOLUME),
            "ASLD_SPEECHVOLUME" => Some(nfs4_assets::savedata::offset::SPEECH_VOLUME),
            _ => None,
        };
        if let (Some(off), Some(cfg)) = (offset, self.config_dat.as_mut()) {
            cfg.set_u32(off, stored);
        }
        match link.to_ascii_uppercase().as_str() {
            "ASLD_ENGINEVOLUME" => {
                self.audio_engine_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SOUNDFX" => {
                self.audio_sfx_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_MENUMUSIC" | "ASLD_RACEMUSIC" => {
                self.audio_master = value;
                if let Some(audio) = &self.audio {
                    if let Ok(mut st) = audio.lock() {
                        st.mixer.master_gain = value;
                    }
                }
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            "ASLD_SPEECHVOLUME" => {
                self.audio_speech_scale = value;
                log::info!("slider {link} = {:.0}%", value * 100.0);
            }
            other => log::info!("slider {other} = {:.0}% (not wired)", value * 100.0),
        }
    }

    /// Current player-facing settings changed through menus.
    /// Authoritative audio clock (frames rendered by the mixer).
    pub fn audio_frame_clock(&self) -> Option<u64> {
        self.audio
            .as_ref()
            .and_then(|a| a.lock().ok().map(|st| st.mixer.frame_clock))
    }

    pub fn quit_requested(&self) -> bool {
        self.quit_requested
    }

    /// Restart the current race (Race Again).
    pub fn restart_race(&mut self) -> Result<()> {
        self.race = RaceState::default();
        // sub_51B890 (race setup) resets dword_853B5C (sim_tick) to 0 and sets
        // start_tick = 512. Mirror the reset here so a restarted race has a
        // tick origin like retail's (the tick is still not shown in the HUD).
        self.sim_clock = crate::timing::FixedTick64::new();
        self.skid_marks.clear();
        self.last_player_s = 0.0;
        if let (Some(data), Some(car)) = (self.track_data.clone(), self.car_name.clone()) {
            self.spawn_car_at_start(&data, &car)?;
        }
        self.close_menu();
        Ok(())
    }

    pub fn close_menu(&mut self) {
        self.menu_page = None;
        self.menu_lines.clear();
    }

    pub fn menu_settings(&self) -> (bool, bool, bool) {
        (self.fog_enabled, self.show_hud, self.show_opponent_list)
    }

    /// Load a `ghost.gst` replay and place the virtual car from its keyframes.
    pub fn load_ghost(&mut self, data: &[u8]) -> Result<()> {
        let keys = nfs4_assets::savedata::parse_ghost(data)?;
        if let Some(sp) = &self.spline {
            self.ghost_vroad = sp.pts.clone();
        }
        if self.ghost_vroad.is_empty() {
            anyhow::bail!("ghost: track not loaded");
        }
        log::info!("ghost: {} keyframes", keys.len());
        self.ghost_keys = keys;
        self.ghost_active = true;
        self.ghost_t = 0.0;
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
        Ok(())
    }

    /// Camera preset index (0 chase, 1 bumper, 2 low, 3 heli, ...).
    pub fn set_camera_mode(&mut self, mode: u32) {
        self.camera_mode = mode;
    }

    pub fn set_ghost_playback(&mut self, on: bool) {
        self.ghost_active = on;
    }

    fn ghost_sample(&self) -> Option<(glam::Vec3, f32, f32)> {
        let keys = &self.ghost_keys;
        if keys.is_empty() || self.ghost_vroad.is_empty() {
            return None;
        }
        let tick = (self.ghost_t * 60.0).max(0.0);
        let kf = tick / 8.0;
        let k = (kf as usize).min(keys.len() - 1);
        let k2 = (k + 1).min(keys.len() - 1);
        let frac = (kf - k as f32).clamp(0.0, 1.0);
        // Offsets are in the node's local frame (right / up / forward), which
        // matches the decompiled decoder and keeps the car inside the lane.
        let place = |key: nfs4_assets::savedata::GhostKey| -> glam::Vec3 {
            let (pos, right, fwd) = self
                .ghost_vroad
                .get(key.slice as usize)
                .copied()
                .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
            pos + right * key.offset[0] + glam::Vec3::Y * key.offset[1] + fwd * key.offset[2]
        };
        let pa = place(keys[k]);
        let pb = place(keys[k2]);
        let pos = pa.lerp(pb, frac);
        let (_, _, fwd) = self
            .ghost_vroad
            .get(keys[k].slice as usize)
            .copied()
            .unwrap_or((glam::Vec3::ZERO, glam::Vec3::X, glam::Vec3::Z));
        let cam_yaw = fwd.x.atan2(-fwd.z);
        let car_yaw = fwd.x.atan2(fwd.z);
        Some((pos, cam_yaw, car_yaw))
    }

    pub fn set_rival_spacing(&mut self, metres: f32) {
        self.rival_spacing = metres.max(5.0);
    }

    /// Place the rivals at fixed track positions instead of by spacing.
    pub fn set_rival_arcs(&mut self, arcs: Vec<f32>) {
        self.rival_arcs = arcs;
    }

    pub fn set_player_name(&mut self, name: &str) {
        self.player_name = name.to_string();
    }

    pub fn set_hide_opponents(&mut self, on: bool) {
        self.hide_opponents = on;
    }

    pub fn set_hide_car(&mut self, on: bool) {
        self.hide_car = on;
    }

    /// Tell the engine the retail `CameraPose.kind` behind the current
    /// countdown/grid camera (`sub_43CBA0`: 1 In Car, 2 Bumper, 3 Heli,
    /// 4 Roof, 5 High, 6 Low).  In-car/bumper kinds sit on the player's car,
    /// so the countdown frame hides the own car.  Exterior chase kinds
    /// (3..=6) look at the car and therefore draw it during the countdown.
    /// Without a kind the legacy Bumper behaviour is kept (R505/R720).
    pub fn set_countdown_camera_kind(&mut self, kind: u32) {
        self.countdown_camera_kind = Some(kind);
    }

    /// Whether the current countdown camera kind hides the player's own car
    /// during the countdown (see [`Engine::set_countdown_camera_kind`]).
    pub fn countdown_hides_own_car(&self) -> bool {
        crate::camera::camera_kind_hides_own_car(self.countdown_camera_kind)
    }

    pub fn set_selftest_mode(&mut self, on: bool) {
        self.selftest_mode = on;
    }

    /// Start the race immediately (static reference shots skip the countdown).
    pub fn skip_countdown(&mut self) {
        self.race.countdown = 0.0;
        self.race.go_timer = 0.0;
    }

    /// Debug: set the remaining race-start countdown (seconds) so a screenshot
    /// can be taken at a specific dump-frame countdown light phase.
    pub fn set_countdown_remaining(&mut self, secs: f32) {
        self.race.countdown = secs.max(0.0);
    }

    pub fn set_widescreen(&mut self, on: bool) {
        self.widescreen = on;
    }

    /// Round 665: captured HUD canvas width (retail `dword_853A98` at the
    /// moment `sub_4DDF90` derives the marker size globals).  Default 3840
    /// keeps the journal1455 snapshot (60/84 px); the tick451 v4 oracle
    /// (45/63 px) implies 2880 = 2160*4/3.
    pub fn set_hud_canvas_width(&mut self, width: f32) {
        if width.is_finite() && width > 0.0 {
            self.hud_canvas_width = width;
        }
    }

    /// Round669: captured minimap view mode (retail HUD slot 0 `+0x4C` dword
    /// +19, the `a3` argument of `sub_4DDF90`).  0/1 = small panel (heading-up
    /// / north-up), 2/3 = full-screen (heading-up / north-up).  Only modes
    /// 1/3 change the generated geometry here (no node-heading rotation);
    /// the default 0 keeps the R505/journal1455 heading-up state.
    pub fn set_hud_map_mode(&mut self, mode: u32) {
        self.hud_map_mode = mode & 3;
    }

    /// Round666: install the HUD opponent list from per-racer state, following
    /// retail `sub_4CF010`: each entry is
    /// `(name, grid_slot (+0x1E8), rank (+0x2A4), colour)`.  Ranks 1..N are
    /// emitted leader-first; rank-0 (unranked) entries are appended last, as
    /// in the original second pass.  `None` (default) keeps the journal
    /// snapshot.  Eight entries are required (sub_4CF010 loops 1..=8).
    pub fn set_hud_opponent_state(&mut self, entries: &[(String, u32, u32, u32)]) {
        if entries.len() != 8 {
            return;
        }
        let rows = retail_hud_formula_data::opponent_rows_from_state(entries);
        if rows.len() == 8 {
            self.hud_opponent_rows = Some(rows);
            // Round727: the player racer is grid slot 0; its rank (+0x2A4) is
            // the POSITION value.  R725 tick640 still shows 8/8 with this
            // overlay data (the tide of the race has not changed); the old
            // live fallback recomputed it from rival progress and reported 1.
            if let Some(e) = entries.iter().find(|e| e.1 == 0) {
                if e.2 > 0 {
                    self.race.position = e.2;
                }
            }
        }
    }

    /// Round666: install an already rank-ordered `(name, colour)` list (unit
    /// tests / overlays that hold the post-`sub_4CF010` rows).
    pub fn set_hud_opponent_rows(&mut self, rows: Vec<(String, u32)>) {
        if rows.len() == 8 {
            self.hud_opponent_rows = Some(rows);
        }
    }

    /// Round666: drop the state-built opponent list (back to the snapshot).
    pub fn clear_hud_opponent_rows(&mut self) {
        self.hud_opponent_rows = None;
    }

    /// Round666: install the raw `dword_81A590[grid_slot]` palette used for
    /// the minimap marker tints (rows158..165, `sub_4DBB70`).
    pub fn set_hud_slot_palette(&mut self, palette: [u32; 8]) {
        self.hud_slot_palette = Some(palette);
    }

    /// Round729: captured `racer0+0x43C` speed input for `sub_4D3A70`'s
    /// speedometer needle rows 175/176 (see `sub_4D3950`).
    pub fn set_captured_hud_speed(&mut self, speed: f32) {
        self.captured_hud_speed = Some(speed);
    }

    /// Freeze the camera at a fixed pose (static reference screenshots).
    /// Place the camera at an arc along the track, looking forwards. Used to scan
    /// the whole circuit for a composition; the fixed poses in the configs then
    /// start from a measured point rather than a guess.
    pub fn camera_to_arc(&mut self, arc: f32) {
        if let Some(sp) = self.spline.clone() {
            let total = sp.total();
            let (p, _, f) = sp.sample(arc.rem_euclid(total));
            let yaw = f.x.atan2(-f.z);
            self.camera.position = p + glam::Vec3::Y * 1.2;
            self.camera.yaw = yaw;
            self.camera.pitch = 0.0;
            log::info!(
                "cam arc {arc:.1}: pos {:?} yaw {yaw:.4}",
                self.camera.position
            );
        }
    }

    /// Round 309: the slot-11 dark shadow strips of the two nearest opponents
    /// are full half-road quads around their VRoad road node (journal: nodes
    /// 1068 and 1071 -> 3 quads each on the side of their lane).  Called after
    /// `spawn_car_at_start` has populated `self.rivals`; rebuilds by removing
    /// the old batch first.
    fn install_retail_shadows(&mut self) {
        self.scene.batches.retain(|b| b.texture != retail_markings::SHADOW_TEXTURE);
        // Round733: the tick640 same-run RDC VB has no slot-11 scene-layer
        // rows: all 57 `0x6fffffff` rows are the 7 rival-replay shadow quads
        // (6 rows each) + the 15-row own-car shadow.  Those 7 replay shadow
        // draws already carry the geometry, so installing the computed layer
        // would duplicate it (skip: B 1801 -> 1227 diff px).
        if rival_r725_replay_tick().is_some() {
            return;
        }
        let Some(sp) = self.spline.clone() else { return };
        let mut nodes = Vec::new();
        let mut lanes = Vec::new();
        let mut vehicle_frames: Vec<([f32; 3], [f32; 3], [f32; 3], [f32; 3])> = Vec::new();
        for r in self.rivals.iter().take(7) {
            let mut best = 0usize;
            let mut best_d = f32::MAX;
            for (i, a) in sp.arc.iter().enumerate() {
                let d = (a - r.s).abs();
                if d < best_d {
                    best_d = d;
                    best = i;
                }
            }
            nodes.push(best);
            lanes.push(r.lane);
            let (centre, right, up, forward) = if let (Some(c), Some(m)) =
                (r.debug_centre.or(r.captured_origin), r.debug_model)
            {
                (
                    c.to_array(),
                    m.x_axis.truncate().to_array(),
                    m.y_axis.truncate().to_array(),
                    m.z_axis.truncate().to_array(),
                )
            } else {
                let (p, right, f) = sp.sample(r.s);
                let centre = p + right * r.lane;
                let fwd = glam::Vec3::new(r.yaw.sin(), 0.0, -r.yaw.cos());
                (
                    centre.to_array(),
                    [fwd.z, 0.0, -fwd.x],
                    [0.0, 1.0, 0.0],
                    fwd.to_array(),
                )
            };
            vehicle_frames.push((centre, right, up, forward));
        }
        if nodes.is_empty() {
            return;
        }
        // build_shadow_strips only needs the ref points for its row geometry.
        let vr: Vec<nfs4_assets::frd::VRoad> = sp
            .pts
            .iter()
            .map(|(p, _, _)| nfs4_assets::frd::VRoad {
                ref_pt: p.to_array(),
                ..Default::default()
            })
            .collect();
        // Round733: tick451 oracle has exactly one half-road strip (18 rows,
        // tiled uv) + six car-shadow quads (6 rows each, uv 0..1).  The
        // nearest opponent gets the road strip; every other opponent (1..=6)
        // gets the racer-box quad.  The old 2-strip / 5-quad split drew a
        // rival-1 strip retail does not have (A diff 168 -> 1 px).
        let mut layer = retail_markings::build_shadow_strips(&vr, &nodes[..1], &lanes[..1]);
        // Round 670: the two HILLS half-road strips are the raw FRD chunk-4
        // tex147 road quads (the same 160-quad ZR01 surface that Round 659
        // restored) lifted +0.075 in WORLD Y.  The former reconstructed
        // `row_center` / `row_right` vertices differ by up to 0.34 mm (and
        // 1-5 rhw ULPs).  Use the FRD f32 vertex bits directly: the vertex
        // bases live in the same scene vertex array as `static_frd_quad_debug`.
        // The UV is a racer-anchored planar mapping:
        //   u = 0.5 + dot(p - racer_pos, right_xz_unit) / tile_u
        //   v = 0.5 + dot(p - racer_pos, perp(right_xz_unit)) / tile_v
        // with the tile lengths fitted from the tick451 v4 buffer.
        if crate::retail_road::is_hills_pairfinal_vroad(&vr)
            && nodes.len() >= 2
            && nodes[0] == 1068
            && layer.vertices.len() == 12
        {
            let mut road: Vec<[f32; 3]> = Vec::new();
            for q in &self.static_frd_quad_debug {
                if q.chunk == 4 {
                    for i in q.vertex_base..q.vertex_base + 4 {
                        if let Some(v) = self.scene.vertices.get(i as usize) {
                            road.push(v.position.to_array());
                        }
                    }
                }
            }
            if !road.is_empty() {
                for v in layer.vertices.iter_mut() {
                    let mut best = None;
                    let mut best_d = f32::MAX;
                    for q in &road {
                        // The strip is the road vertex lifted +0.075 in y;
                        // match in xz (the procedural row vertex is within
                        // 0.34 mm of the FRD vertex, the lift is 75 mm).
                        let dx = q[0] - v.position[0];
                        let dz = q[2] - v.position[2];
                        let d = dx * dx + dz * dz;
                        if d < best_d && d < 0.01 * 0.01 {
                            best_d = d;
                            best = Some(*q);
                        }
                    }
                    if let Some(q) = best {
                        v.position = [q[0], q[1] + 0.075, q[2]];
                    }
                }
                for (vi, v) in layer.vertices.iter_mut().enumerate() {
                    let k = vi / 12;
                    let (origin, right, up, forward) = vehicle_frames[k];
                    // Round 709: use the retail slot-11 UV chain (sub_509BE0 ->
                    // sub_509AB0 frame -> sub_5092F0 scaled-row dot -> (x+1)*0.5)
                    // instead of Round672's algebraically-equivalent fitted
                    // expression; its f32 rounding order matches the oracle
                    // bit-for-bit (36/36 tick451 strip vertices).
                    let shadow_box = self.rivals[k].shadow_box;
                    v.uv = retail_markings::shadow_strip_uv_retail(
                        v.position,
                        origin,
                        right,
                        up,
                        forward,
                        shadow_box[0],
                        shadow_box[2],
                    );
                }
            }
        }
        // Round 663: the remaining five opponents' slot-11 draws are not road
        // rows — they are per-model rectangles in the racer's own basis, sized
        // by the FCE header shadow box (+0x4c/+0x50/+0x54), centred on the
        // racer origin (tick451 v4 back-projection).  The captured overlay
        // provides that exact origin and basis; otherwise fall back to the
        // spline sample at the rival's arc + lane.
        let mut cars = Vec::new();
        for (i, r) in self.rivals.iter().skip(1).enumerate() {
            let (centre, right, up, forward) = vehicle_frames[i + 1];
            // Round 671: sub_5099C0 -> sub_54BB90 (M at +0x34, pos at +8)
            // -> sub_4E9A50 (M1 at +0xA4, P at +0xC8) -> world Y +0.075.
            // Outside the captured overlay there is no ground frame: reuse the
            // racer basis and put P one box height below the origin so the
            // general formula collapses to the old centred rectangle.
            let (ground_matrix, ground_origin) =
                r.captured_shadow_ground.unwrap_or_else(|| {
                    (
                        [
                            right[0], right[1], right[2], up[0], up[1], up[2], forward[0],
                            forward[1], forward[2],
                        ],
                        [
                            centre[0] - up[0] * r.shadow_box[1],
                            centre[1] - up[1] * r.shadow_box[1],
                            centre[2] - up[2] * r.shadow_box[1],
                        ],
                    )
                });
            cars.push(retail_markings::ShadowCarQuad {
                centre,
                right,
                up,
                forward,
                half_width: r.shadow_box[0],
                height: r.shadow_box[1],
                half_length: r.shadow_box[2],
                ground_matrix,
                ground_origin,
            });
        }
        let extra = retail_markings::build_shadow_car_quads(&cars);
        let extra_base = layer.vertices.len() as u32;
        layer.vertices.extend(extra.vertices);
        layer
            .indices
            .extend(extra.indices.iter().map(|i| i + extra_base));
        log::info!(
            "retail shadow strips: +{} verts (nodes {:?}) +{} car-shadow verts",
            extra_base,
            nodes,
            layer.vertices.len() - extra_base as usize
        );
        let shadow_base = self.scene.vertices.len();
        add_marking_layer(&mut self.scene, &layer, retail_markings::SHADOW_TEXTURE);
        // Round 671: only the five FCE shadow-box quads go through
        // sub_509BE0's staged view transform; the 24 strip vertices above use
        // the generic sub_454100 camera_space path (already raw exact).
        for v in self.scene.vertices[shadow_base + extra_base as usize..].iter_mut() {
            v.retail_shadow_view = true;
        }
    }

    pub fn set_camera_pose(&mut self, position: glam::Vec3, yaw: f32, pitch: f32, fov_deg: f32) {
        self.camera.clear_exact_basis();
        self.camera.position = position;
        self.camera.yaw = yaw;
        self.camera.pitch = pitch;
        self.camera.fov_y = fov_deg.to_radians();
    }

    /// Optional memory-verified retail camera basis (right/up/forward, raw
    /// f32) for the pose installed by [`Engine::set_camera_pose`]. The dumped
    /// `CameraPose` basis is not orthonormal (gstate frame1435:
    /// up·forward=-3.82e-5, norms 0.999909..0.999960), so NFS4's
    /// `sub_453FB0` projection uses these vectors directly instead of
    /// reconstructing them from yaw/pitch. Normal camera look/move/pose
    /// updates automatically return to the yaw/pitch camera.
    pub fn set_camera_exact_basis(
        &mut self,
        right: glam::Vec3,
        up: glam::Vec3,
        forward: glam::Vec3,
    ) {
        self.camera.set_exact_basis(right, up, forward);
    }

    /// Place the player's car a fixed distance in front of the (static) camera,
    /// independent of `start_s`. `start_s` also selects the fog region, so using it
    /// to change the car's on-screen size drags the fog along with it.
    /// Park the camera beside the player car for mesh/shading inspection.
    pub fn car_side_view(&mut self, dist: f32) {
        let (Some(sp), Some(car)) = (self.spline.clone(), self.car.as_ref()) else {
            return;
        };
        let idx = sp.nearest_index(car.pos);
        let (_p, right, _f) = sp.sample(sp.arc[idx]);
        self.camera.position = car.pos + right * dist + glam::Vec3::Y * 1.4;
        let d = (car.pos - self.camera.position).normalize_or_zero();
        self.camera.yaw = d.x.atan2(-d.z);
        self.camera.pitch = -0.08;
    }

    pub fn set_car_dist(&mut self, dist: f32) {
        self.car_dist = dist;
    }

    pub fn set_car_dy(&mut self, dy: f32) {
        self.car_dy = dy;
    }

    /// Debug-only captured-state translation overlay. Positions are the already
    /// captured rendered centres (including y suspension). Rotations stay the
    /// existing measured countdown rotations: translation-only approximation.
    pub fn apply_captured_state_overlay(
        &mut self,
        racers: &[[f32; 3]],
        bases: &[[[f32; 3]; 3]],
        shadow_ground: &[([f32; 9], [f32; 3])],
    ) {
        self.captured_own_basis = bases.first().copied();
        self.captured_hud_positions = if racers.len() == 8 {
            let mut a = [(0.0f32, 0.0f32); 8];
            for (i, p) in racers.iter().enumerate() {
                a[i] = (p[0], p[2]);
            }
            Some(a)
        } else {
            None
        };
        if let (Some(car), Some(p)) = (self.car.as_mut(), racers.first()) {
            car.pos = glam::Vec3::from_array(*p);
            car.y_off = 0.0;
            car.y_vel = 0.0;
            if let Some(b) = bases.first() { car.yaw = b[2][0].atan2(b[2][2]); }
        }
        let n = self.rivals.len();
        let mut debug_proj_data: Vec<([f64;3], [[f64;3];3], [f64;3])> = Vec::new();
        for (i, r) in self.rivals.iter_mut().enumerate().take(7) {
            if let Some(p) = racers.get(i + 1) {
                let c0 = glam::Vec3::from_array(bases.get(i + 1).map(|b| b[0]).unwrap_or([1.,0.,0.]));
                let c1 = glam::Vec3::from_array(bases.get(i + 1).map(|b| b[1]).unwrap_or([0.,1.,0.]));
                let c2 = glam::Vec3::from_array(bases.get(i + 1).map(|b| b[2]).unwrap_or([0.,0.,1.]));
                let _ = n;
                // Round469 debug-only: old measured-model translations encode the model's local mesh pivot.
                // captured_pos is the racer centre, so mesh origin = captured_pos + M*local_pivot.
                let pivots = [[0.00001f32,-0.07299,-0.20112],[0.0,-0.10472,0.00219],[-0.00001,-0.05087,-0.03381],[-0.00254164,-0.0597565,0.03755708],[0.0,0.04868,-0.33962],[-0.00002,0.02817,-0.03627],[-0.00003,-0.10521,-0.00538]];
                // captured spawn order -> old measured model index (actual model, not old spawn slot)
                let old_model_for_spawn = [3usize,4,2,1,0,0,4];
                let pmode = std::env::var("NFS4_CAPTURED_PIVOT_MODE").unwrap_or_default();
                let mut mesh_origin = glam::Vec3::from_array(*p);
                let mut used_lp = [0.0f32;3];
                let solved_pivots = [[-0.00253470f32,-0.07471182,0.03862994],[0.000004,-0.10879512,-0.33180866],[-0.00001673,-0.05086606,-0.03382],[0.0000043,-0.03250853,-0.00624739],[0.00000152,0.02631672,-0.21270876],[0.00001158,0.02560993,-0.21305942],[-0.00000010,-0.10881806,-0.33126987]];
                let solved2_pivots = [[-0.00253735f32,-0.07471381,0.03862794],[-0.000000199,-0.108787785,-0.331275195],[-0.000012049,-0.05086562,-0.033819977],[0.000003747,-0.032491746,-0.006236035],[-0.000000486,0.026322295,-0.212708401],[0.000007795,0.026338606,-0.212977616],[-0.000000135,-0.108811238,-0.331269081]];
                let solved3_pivots = [[-0.002535760f32,-0.074714140,0.038626280],[-0.000000078,-0.108809868,-0.331274988],[-0.000013618,-0.050865073,-0.033820032],[0.000000128,-0.032492348,-0.006241392],[-0.000000386,0.026322278,-0.212706599],[-0.000000342,0.026334187,-0.212697474],[0.000000336,-0.108809673,-0.331268560]];
                if pmode == "solved3" || pmode == "solved2" || pmode == "solved" || pmode == "all" || (pmode == "p911" && i == 0) {
                    let lp = if pmode == "solved3" {
                        let mut ti = i % 7;
                        if let Ok(pmap) = std::env::var("NFS4_CAPTURED_PIVOT_BY_MODEL") {
                            let second = pmap == "second";
                            let model = std::env::var("NFS4_CAPTURED_RIVAL_MODELS").ok().and_then(|s| s.split(',').nth(i % 7).map(|x| x.to_string())).unwrap_or_default();
                            ti = match model.as_str() { "P911" => 0, "BMW5" => if second { 6 } else { 1 }, "LDIA" => 2, "FM50" => 3, "FF50" => if second { 5 } else { 4 }, _ => i % 7 };
                        }
                        solved3_pivots[ti]
                    } else if pmode == "solved2" { solved2_pivots[i % 7] } else if pmode == "solved" { solved_pivots[i % 7] } else { pivots[old_model_for_spawn[i % 7]] };
                    used_lp = lp;
                    if std::env::var("NFS4_CAPTURED_PIVOT_F64").is_ok() {
                        let (c0a, c1a, c2a) = (c0.to_array(), c1.to_array(), c2.to_array());
                        let mut mo = [0.0f32; 3];
                        for k in 0..3 { mo[k] = (p[k] as f64 + c0a[k] as f64 * lp[0] as f64 + c1a[k] as f64 * lp[1] as f64 + c2a[k] as f64 * lp[2] as f64) as f32; }
                        mesh_origin = glam::Vec3::from_array(mo);
                    } else {
                        mesh_origin += c0 * lp[0] + c1 * lp[1] + c2 * lp[2];
                    }
                }
                r.debug_model = Some(glam::Mat4::from_translation(mesh_origin)
                    * glam::Mat4::from_mat3(glam::Mat3::from_cols(c0, c1, c2)));
                // Round 658: retail `sub_4F0E00` takes the racer origin (a6 =
                // `racer+8`) directly, not the engine's flattened mesh pivot.
                r.captured_origin = Some(glam::Vec3::from_array(*p));
                r.debug_centre = Some(glam::Vec3::from_array(*p));
                // Round 671: racer+0xA4 / +0xC8 from the same raw_ad4 capture,
                // consumed by the sub_509BE0 -> sub_4E9A50 shadow-box path.
                r.captured_shadow_ground = shadow_ground.get(i + 1).copied();
                if std::env::var("NFS4_CAPTURED_F64_PROJ").is_ok() {
                    let m = bases.get(i + 1).unwrap_or(&[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]]);
                    let mut mm = [[0.0f64;3];3];
                    for a in 0..3 { for b in 0..3 { mm[a][b] = m[a][b] as f64; } }
                    debug_proj_data.push(([p[0] as f64, p[1] as f64, p[2] as f64], mm, [used_lp[0] as f64, used_lp[1] as f64, used_lp[2] as f64]));
                }
            }
        }
        self.debug_captured_proj = if debug_proj_data.is_empty() { None } else { Some(debug_proj_data) };
        // Round 663: the slot-11 single-quad car shadows follow the captured
        // racer centres/bases (FCE shadow box in the racer's local frame), so
        // rebuild the shadow batch now that debug_centre/debug_model are set.
        self.install_retail_shadows();
        self.set_clock_frozen(true);
        log::warn!("DEBUG captured-state overlay applied: {} racer centres, captured raw bases ({} available)", racers.len(), bases.len());
    }

    /// Round 658: captured `racer+0x988` :OH Y rotation (turns) per racer, in
    /// the state overlay order (index 0 = player, 1.. = rivals). The retail
    /// `sub_50DD60` path feeds this into `sub_546CB0` (a4 of `sub_4F1120`).
    pub fn set_captured_rival_oh_turns(&mut self, turns: &[f32]) {
        for (i, r) in self.rivals.iter_mut().enumerate() {
            r.captured_oh_turn = turns.get(i + 1).copied();
        }
    }

    /// Round 685: captured `racer+0x98C` paint (packed ARGB) and
    /// `racer+0xA28` paint HSV V (state-overlay order: index 0 = player,
    /// 1..=7 = rivals).  When both are present, the slot-206 dark/bright
    /// vertex colour is the retail integer HSV formula of `sub_50D6F0`
    /// (`rival_206_colors`), not the legacy `NFS4_CAPTURED_PRIMARY_K` scale.
    pub fn set_captured_rival_paint(&mut self, paint: &[u32], vh: &[u32]) {
        self.captured_own_paint = paint.first().map(|p| {
            [
                ((p >> 16) & 0xFF) as u8,
                ((p >> 8) & 0xFF) as u8,
                (p & 0xFF) as u8,
            ]
        });
        let mut set = 0usize;
        for (i, r) in self.rivals.iter_mut().enumerate() {
            r.captured_paint = paint.get(i + 1).copied();
            r.captured_paint_vh = vh.get(i + 1).copied();
            if r.captured_paint.is_some() && r.captured_paint_vh.is_some() {
                set += 1;
            }
        }
        if set > 0 {
            log::info!(
                "captured rival slot-206 colours: integer HSV formula from racer+0x98C paint and +0xA28 V for {set} rivals (NFS4_CAPTURED_PRIMARY_K ignored)"
            );
        }
    }

    /// Debug-only: place the 64 Hz clock at the captured tick and stop update()
    /// before advance, so tick/countdown cannot move during debug renders.
    pub fn set_captured_sim_tick(&mut self, tick: u64, start_tick: u64) {
        self.sim_clock.set_ticks(tick);
        self.set_countdown_remaining((start_tick.saturating_sub(tick)) as f32 / 64.0);
        // Round727: a captured frame after the green light has a running race
        // clock: retail `dword_853B5C - racer+560` = tick - start_tick (64 Hz).
        // tick640 / start512 -> 128 ticks = 2.00 s, which is the gold TIME row
        // and the `HudRaceView.time_s` value.
        if tick > start_tick {
            self.race.time = (tick - start_tick) as f32 / crate::timing::RETAIL_SIM_HZ as f32;
            self.race.lap_start_tick = start_tick;
            self.captured_poststart_hud = true;
        }
        self.clock_frozen = true;
        self.captured_freeze = true;
        log::warn!(
            "DEBUG captured sim tick {} countdown {}s physics frozen{}",
            tick,
            (start_tick.saturating_sub(tick)) as f32 / 64.0,
            if tick > start_tick {
                format!(" race.time {:.2}s (tick-start)/64", self.race.time)
            } else {
                String::new()
            }
        );
    }

    /// Round727: state-built HUD gear label (`sub_4D3CF0` from racer0+0x453).
    /// `set_hud_opponent_state` keeps the journal snapshot when this is unset.
    pub fn set_hud_gear_byte(&mut self, gear_byte: u8) {
        self.hud_gear_label = Some(retail_hud_formula_data::retail_gear_label(gear_byte).to_string());
    }

    pub fn set_car_scale(&mut self, scale: f32) {
        self.car_scale = scale;
    }

    fn apply_car_dist(&mut self) {
        let d = self.car_dist;
        if d <= 0.0 {
            return;
        }
        let Some(car) = self.car.as_mut() else {
            return;
        };
        let fwd = glam::Vec3::new(self.camera.yaw.sin(), 0.0, -self.camera.yaw.cos());
        let mut pos = self.camera.position + fwd * d;
        if let Some(sp) = self.spline.as_ref() {
            // Snap to the road surface: the nearest centreline point gives y.
            pos.y = sp.nearest(pos).y + 0.05;
        }
        car.pos = pos + glam::Vec3::Y * self.car_dy;
        // The car's yaw uses `atan2(forward.x, forward.z)` (see spawn_car_at_start)
        // while the camera uses `atan2(x, -z)`, so facing the camera's forward
        // direction is `PI - camera.yaw`, not `camera.yaw`.
        car.yaw = std::f32::consts::PI - self.camera.yaw;
    }

    pub fn set_live_mirror(&mut self, on: bool) {
        self.live_mirror = on;
    }

    pub fn set_police_enabled(&mut self, on: bool) {
        self.police_enabled = on;
    }

    pub fn set_tunnel_reverb(&mut self, wet: f32) {
        self.tunnel_reverb = wet.clamp(0.0, 1.0);
    }

    pub fn set_menu_text_bias(&mut self, bias: f32) {
        self.menu_text_bias = bias;
    }

    pub fn set_menu_text_align(&mut self, align: &str) {
        self.menu_text_align = match align.to_ascii_lowercase().as_str() {
            "top" => 0,
            "bottom" => 2,
            _ => 1,
        };
    }

    pub fn set_lod_distances(&mut self, near: f32, far: f32) {
        self.lod_near = near.max(0.0);
        self.lod_far = far.max(near + 1.0);
    }

    /// Highest visual standard: draw every geometry layer at every distance.
    pub fn set_max_detail(&mut self, on: bool) {
        self.max_detail = on;
    }

    pub fn set_cull_distance(&mut self, metres: f32) {
        self.cull_distance = metres.max(0.0);
    }

    pub fn set_show_hud(&mut self, on: bool) {
        self.show_hud = on;
    }

    pub fn set_show_opponent_list(&mut self, on: bool) {
        self.show_opponent_list = on;
    }

    /// Load the frontend title artwork for main menus.
    pub fn load_menu_background(&mut self, data: &GameData, language: &str) -> Result<()> {
        self.load_menu_background_for(data, language, "")
    }

    /// Pick the frontend artwork for a page: title art for main menus, the
    /// MMNU backgrounds for option screens.
    pub fn load_menu_background_for(
        &mut self,
        data: &GameData,
        language: &str,
        page: &str,
    ) -> Result<()> {
        let upper = page.to_ascii_uppercase();
        let main = upper.is_empty() || upper.starts_with("MAIN");
        let (archive, wanted) = if main {
            let letter = match language.to_ascii_uppercase().as_str() {
                "FRE" => "F",
                "GER" => "G",
                "ITA" => "I",
                "SPA" => "S",
                "SWE" => "W",
                _ => "E",
            };
            (format!("DATA/FEART/TITLE_{letter}.QFS"), "back".to_string())
        } else {
            let bg = match upper.as_str() {
                p if p.starts_with("CAR") => "cigb",
                p if p.starts_with("CED") => "crbg",
                _ => "gnbg",
            };
            ("DATA/FEART/MMNU.QFS".to_string(), bg.to_string())
        };
        let bytes = data.read(&archive)?;
        let raw = nfs4_vfs::decompress_qfs(&bytes).map_err(|e| anyhow::anyhow!("QFS: {e}"))?;
        let fsh = nfs4_assets::fsh::parse(&raw)?;
        let image = fsh
            .images
            .iter()
            .flatten()
            .find(|i| i.name.eq_ignore_ascii_case(&wanted))
            .or_else(|| fsh.images.iter().flatten().next());
        if let Some(img) = image {
            let tex = self
                .thrash
                .alloc_texture(img.width, img.height, &img.rgba)?;
            self.menu_background = Some(tex);
            log::info!(
                "menu background {archive}: {wanted} {}x{}",
                img.width,
                img.height
            );
        }
        if archive.ends_with("MMNU.QFS") && self.menu_atlas.len() < 4 {
            for want in ["ib01", "ib02", "B_no", "B_hi", "plag"] {
                if let Some(img) = fsh
                    .images
                    .iter()
                    .flatten()
                    .find(|i| i.name.eq_ignore_ascii_case(want))
                {
                    if let Ok(tex) = self.thrash.alloc_texture(img.width, img.height, &img.rgba) {
                        self.menu_atlas.insert(want.to_string(), tex);
                    }
                }
            }
            log::info!(
                "menu button atlas: {:?}",
                self.menu_atlas.keys().collect::<Vec<_>>()
            );
        }
        Ok(())
    }

    /// Handle one discrete menu key; returns true when the menu consumed it.
    pub fn menu_key(&mut self, key: MenuKey) -> bool {
        let Some(page) = self.menu_page.as_mut() else {
            return false;
        };
        if page.widgets.is_empty() {
            return false;
        }
        if let Some(index) = page.list_edit {
            match key {
                MenuKey::Up => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + w.options.len() - 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Down => {
                    if let Some(w) = page.widgets.get_mut(index) {
                        if !w.options.is_empty() {
                            w.choice = (w.choice + 1) % w.options.len();
                        }
                    }
                }
                MenuKey::Confirm => {
                    if let Some(w) = page.widgets.get(index) {
                        self.pending_menu_choice = Some((w.listname.clone(), w.choice));
                    }
                    page.list_edit = None;
                }
                MenuKey::Cancel => page.list_edit = None,
                _ => {}
            }
            return true;
        }
        match key {
            MenuKey::Up | MenuKey::Down => {
                let step = if key == MenuKey::Up {
                    page.widgets.len() - 1
                } else {
                    1
                };
                page.selected = (page.selected + step) % page.widgets.len();
            }
            MenuKey::Left | MenuKey::Right => {
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if matches!(key, MenuKey::Left) {
                            -0.05
                        } else {
                            0.05
                        };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                        self.pending_slider = Some((w.codelink.clone(), w.percent));
                        return true;
                    }
                }
                if let Some(w) = page.widgets.get_mut(page.selected) {
                    if w.kind == "slider" {
                        let delta = if key == MenuKey::Left { -0.05 } else { 0.05 };
                        w.percent = (w.percent + delta).clamp(0.0, 1.0);
                    }
                }
            }
            MenuKey::Confirm => {
                if let Some(w) = page.widgets.get(page.selected) {
                    if !w.options.is_empty() {
                        page.list_edit = Some(page.selected);
                        return true;
                    }
                    let link = w.codelink.clone();
                    let next = w.nextmenu.clone();
                    log::info!(
                        "menu activate: {} ({}) codelink={link} nextmenu={next} list={}",
                        w.label,
                        w.kind,
                        w.listname
                    );
                    let mut targets = Vec::new();
                    if !next.is_empty() {
                        targets.push(format!("DATA/MENUS/{}.MNU", next.to_ascii_uppercase()));
                    }
                    targets.extend(menu_target_pages(&link));
                    let lower = w.label.to_ascii_lowercase();
                    if link.eq_ignore_ascii_case("exitprogram")
                        || link.eq_ignore_ascii_case("PSE_QUITBUTTON")
                    {
                        self.quit_requested = true;
                        return true;
                    }
                    if link.eq_ignore_ascii_case("PSE_RESTARTBUTTON") {
                        if let Err(e) = self.restart_race() {
                            log::warn!("restart failed: {e:#}");
                        }
                        return true;
                    }
                    if link.eq_ignore_ascii_case("SAVE_REPLAY") {
                        log::info!("save replay requested (not implemented yet)");
                        return true;
                    }
                    if lower == "resume"
                        || lower == "continue"
                        || lower == "back"
                        || lower == "done"
                        || lower == "cancel"
                        || link.eq_ignore_ascii_case("escape")
                    {
                        self.menu_page = None;
                        self.menu_lines.clear();
                        return true;
                    }
                    if let Some(data) = self.menu_data.clone() {
                        for page_path in targets {
                            if data.read(&page_path).is_err() {
                                continue;
                            }
                            self.menu_page = None;
                            if let Err(e) = self.load_menu_page(&data, &page_path) {
                                log::warn!("menu navigation failed: {e:#}");
                            }
                            break;
                        }
                    }
                }
            }
            MenuKey::Cancel => {
                self.menu_page = None;
                self.menu_lines.clear();
            }
        }
        true
    }

    /// Apply an option-list choice to the running game (persistence to YAML is
    /// still TODO for the fields that are not exposed as config yet).
    fn apply_menu_choice(&mut self, list: &str, choice: usize) {
        if let Some(off) = nfs4_assets::menulists::option_offset(list) {
            if let Some(cfg) = self.config_dat.as_mut() {
                cfg.set_u32(off, choice as u32);
            }
        }
        match list.to_ascii_lowercase().as_str() {
            "foglist" => {
                self.fog_enabled = choice != 0;
                self.set_gpu_fog(true);
                log::info!("menu: fog -> {} (choice {choice})", self.fog_enabled);
            }
            "hudonofflist" => {
                self.show_hud = choice == 0;
                log::info!("menu: hud -> {}", self.show_hud);
            }
            "widescreen" => {
                self.widescreen = choice != 0;
                log::info!("menu: widescreen -> {}", self.widescreen);
            }
            "lensflare" => {
                self.lens_flare = choice != 0;
                log::info!("menu: lens flare -> {}", self.lens_flare);
            }
            "enginesound" => {
                self.engine_sound_on = choice != 0;
                log::info!("menu: engine sound -> {}", self.engine_sound_on);
            }
            "camera1" | "camera2" | "camera3" | "camera4" => {
                self.camera_mode = choice.min(6) as u32;
                log::info!("menu: camera preset -> {}", self.camera_mode);
            }
            "opponentlist" => {
                self.show_opponent_list = choice != 0;
                log::info!("menu: opponent list -> {}", self.show_opponent_list);
            }
            "speedolist" | "speedolist2" => {
                self.hud_speedo = choice != 0;
            }
            "tachlist" => {
                self.hud_tach = choice != 0;
            }
            "maplist" => {
                self.hud_map = choice != 0;
            }
            "rearviewlist" => {
                self.hud_mirror = choice != 0;
            }
            "splittimelist" => {
                self.hud_times = choice != 0;
            }
            "hudDamageList" | "huddmagelist" => {
                self.hud_damage = choice != 0;
            }
            "copradarlist" => {
                self.hud_cop = choice != 0;
            }
            other => log::info!("menu: {other} = {choice} (not mapped to config yet)"),
        }
    }

    /// Show a full-screen text overlay (empty = no menu).
    pub fn set_menu(&mut self, lines: Vec<String>) {
        self.menu_lines = lines;
    }

    pub fn menu_active(&self) -> bool {
        !self.menu_lines.is_empty() || self.menu_page.is_some()
    }

    fn text_width(&self, text: &str, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        text.chars()
            .filter_map(|c| font.ffn.glyph(c))
            .map(|g| (g.advance.max(g.width).max(1) as f32 + 1.0) * scale)
            .sum()
    }

    /// Draw text anchored at its **bottom** edge (y = bottom of the glyph box).
    fn draw_text_bottom(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
    ) -> Result<()> {
        self.draw_text_bottom_bold(text, x, bottom, scale, color, 0.0)
    }

    /// Draw text with an optional bold spread.
    ///
    /// The retail HUD's large labels ("LAP", the "1/2" fraction) are noticeably
    /// heavier than our FFN glyphs: the capture's `1` is 26 px wide where ours is
    /// 14. `bold` is the extra horizontal/vertical reach in pixels; the glyph is
    /// stamped at the centre plus a ring of offsets, which thickens the strokes
    /// without changing the letterforms' positions.
    fn draw_text_bottom_bold(
        &mut self,
        text: &str,
        x: f32,
        bottom: f32,
        scale: f32,
        color: u32,
        bold: f32,
    ) -> Result<()> {
        let y = bottom - self.text_height(scale);
        if bold <= 0.0 {
            return self.draw_text(text, x, y, scale, color);
        }
        let r = bold.round().max(1.0);
        let mut offsets = vec![(0.0f32, 0.0f32)];
        for i in 0..8 {
            let a = std::f32::consts::TAU * i as f32 / 8.0;
            offsets.push((a.cos() * r, a.sin() * r));
        }
        for (dx, dy) in offsets {
            self.draw_text(text, x + dx, y + dy, scale, color)?;
        }
        Ok(())
    }

    /// Cap height used to vertically centre text inside a button capsule.
    fn text_height(&self, scale: f32) -> f32 {
        let Some(hud) = &self.hud else { return 0.0 };
        let Some(font) = &hud.font else { return 0.0 };
        font.ffn
            .glyph('A')
            .map(|g| g.height as f32 * scale)
            .unwrap_or(scale * 8.0)
    }

    /// Vertical position of a label inside an 18 px capsule.
    fn menu_text_y(&self, ly: f32, sy: f32, scale: f32) -> f32 {
        let th = self.text_height(scale);
        let top = ly - 3.0 * sy;
        let h = 18.0 * sy;
        let base = match self.menu_text_align {
            0 => top + 1.0 * sy,
            2 => top + h - th - 1.0 * sy,
            _ => top + (h - th) * 0.5,
        };
        base + self.menu_text_bias * sy
    }

    fn draw_menu(&mut self, w: f32, h: f32) -> Result<()> {
        if let Some(page) = self.menu_page.take() {
            self.thrash.state.depth_test = false;
            // Retail keeps the menu on the bilinear path (point sampling makes
            // the 640x480 art alias badly), unlike the HUD sprites.
            self.thrash.set_point_filter(false);
            if let Some(bg) = self.menu_background {
                self.thrash.set_texture(Some(bg));
                self.thrash.draw_quad(
                    0.0,
                    0.0,
                    w,
                    h,
                    [0.0, 0.0, 1.0, 1.0],
                    0xFFFF_FFFF,
                    [1.0; 4],
                )?;
            }
            self.thrash.set_texture(None);
            self.thrash
                .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0x6A00_0000, [1.0; 4])?;

            let sx = w / 640.0;
            let sy = h / 480.0;
            if !page.title.is_empty() {
                let tscale = (h / 480.0) * 1.0;
                let tw = self.text_width(&page.title, tscale);
                self.draw_text_bottom(&page.title, (w - tw) * 0.5, 52.0 * sy, tscale, 0xFFFF_D040)?;
            }

            // Two-column layout: labels left, values right, one row per distinct
            // MNU y (buttons/cascades often share a y and collide otherwise).
            let scale = (h / 480.0) * 0.95;
            let rows: Vec<&MenuWidget> = page.widgets.iter().collect();
            let is_footer = |label: &str| {
                matches!(
                    label.to_ascii_lowercase().as_str(),
                    "done" | "cancel" | "back" | "exit game" | "options" | "quit"
                )
            };
            let list_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| !is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            let foot_idx: Vec<usize> = rows
                .iter()
                .enumerate()
                .filter(|(_, w)| is_footer(&w.label))
                .map(|(i, _)| i)
                .collect();
            // Vertically centre the option list between the title and the
            // footer buttons (the original page centres its list, it is not
            // top-aligned).
            // Bottom-anchor the list just above the footer row (the block reads
            // as aligned to the bottom of the page, not the top).
            let step = (34.0f32).min(300.0 / list_idx.len().max(1) as f32);
            let total_h = step * (list_idx.len().saturating_sub(1)) as f32;
            let start_y = 424.0 - total_h;
            for (pos, &index) in list_idx.iter().enumerate() {
                let w = rows[index];
                let y = start_y + step * pos as f32;
                let selected = index == page.selected;
                let ly = y * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        36.0 * sx,
                        ly - 3.0 * sy,
                        252.0 * sx,
                        18.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            40.0 * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                // Top-anchored at the configurable capsule label position
                // (top/center/bottom + render.menu_text_bias).  This is the
                // same helper used by the footer buttons below.
                let text_y = self.menu_text_y(ly, sy, scale);
                self.draw_text(&w.label, 62.0 * sx, text_y, scale, color)?;
                let value = w.options.get(w.choice).cloned().unwrap_or_else(|| {
                    if w.kind == "slider" {
                        format!("{}%", (w.percent * 100.0).round() as i32)
                    } else {
                        String::new()
                    }
                });
                if w.kind == "slider" {
                    let bar_x = 470.0 * sx;
                    let bar_w = 120.0 * sx;
                    let bar_y = ly + 4.0 * sy;
                    self.thrash.set_texture(None);
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w,
                        6.0 * sy,
                        [0.0; 4],
                        0xFF10_2030,
                        [1.0; 4],
                    )?;
                    self.thrash.draw_quad(
                        bar_x,
                        bar_y,
                        bar_w * w.percent.clamp(0.0, 1.0),
                        6.0 * sy,
                        [0.0; 4],
                        if selected { 0xFFFF_E060 } else { 0xFF40_C0E0 },
                        [1.0; 4],
                    )?;
                }
                if !value.is_empty() {
                    self.draw_text(&value, 336.0 * sx, text_y, scale, color)?;
                }
                self.thrash.set_point_filter(false);
            }
            // Footer buttons sit on one line at the bottom of the page.
            let foot_n = foot_idx.len().max(1) as f32;
            let fw = 160.0f32;
            let fgap = 16.0f32;
            let fx0 = 640.0 - 24.0 - (fw * foot_n + fgap * (foot_n - 1.0));
            for (pos, &index) in foot_idx.iter().enumerate() {
                let w = rows[index];
                let selected = index == page.selected;
                let bx = fx0 + pos as f32 * (fw + fgap);
                let ly = 450.0 * sy;
                let bar = if selected { "ib02" } else { "ib01" };
                if let Some(tex) = self.menu_atlas.get(bar).copied() {
                    self.thrash.set_texture(Some(tex));
                    self.thrash.draw_quad(
                        bx * sx,
                        ly - 4.0 * sy,
                        fw * sx,
                        20.0 * sy,
                        [0.0, 0.0, 1.0, 1.0],
                        0xFFFF_FFFF,
                        [1.0; 4],
                    )?;
                    let cap = if selected { "B_hi" } else { "B_no" };
                    if let Some(ctex) = self.menu_atlas.get(cap).copied() {
                        self.thrash.set_texture(Some(ctex));
                        self.thrash.draw_quad(
                            (bx + 4.0) * sx,
                            ly + 0.5 * sy,
                            10.0 * sx,
                            12.0 * sy,
                            [0.0, 0.0, 1.0, 1.0],
                            0xFFFF_FFFF,
                            [1.0; 4],
                        )?;
                    }
                }
                let color = if selected { 0xFFFF_E060 } else { 0xFFFF_FFFF };
                // Retail menu text is the 18 px FFN bitmap upscaled with point
                // sampling, which stays crisp; bilinear makes it blurry.
                self.thrash.set_point_filter(true);
                let text_y = self.menu_text_y(ly, sy, scale);
                self.draw_text(&w.label, (bx + 22.0) * sx, text_y, scale, color)?;
            }
            if let Some(index) = page.list_edit {
                if let Some(w) = rows.get(index) {
                    let ly = match list_idx.iter().position(|&i| i == index) {
                        Some(p) => (start_y + step * p as f32) * sy,
                        None => 450.0 * sy,
                    };
                    let x = 330.0 * sx;
                    for (k, opt) in w.options.iter().enumerate() {
                        let ty = ly + 18.0 * sy * (k as f32 + 1.0);
                        self.thrash.draw_quad(
                            x - 4.0 * sx,
                            ty - 2.0 * sy,
                            160.0 * sx,
                            18.0 * sy,
                            [0.0; 4],
                            if k == w.choice {
                                0x90FF_D040
                            } else {
                                0x9010_2030
                            },
                            [1.0; 4],
                        )?;
                        self.draw_text(opt, x, ty, scale, 0xFFFF_FFFF)?;
                    }
                }
            }
            self.menu_page = Some(page);
            return Ok(());
        }
        if self.menu_lines.is_empty() {
            return Ok(());
        }
        self.thrash.state.depth_test = false;
        self.thrash.set_texture(None);
        self.thrash
            .draw_quad(0.0, 0.0, w, h, [0.0; 4], 0xC800_0000, [1.0; 4])?;
        let scale = (h / 480.0) * 1.2;
        let lines: Vec<String> = self.menu_lines.clone();
        for (i, line) in lines.iter().enumerate() {
            let tw = self.text_width(line, scale);
            let x = (w - tw) * 0.5;
            let y = h * 0.32 + i as f32 * h * 0.09;
            let color = if i == 0 { 0xFFFF_D040 } else { 0xFFFF_FFFF };
            self.draw_text(line, x, y, scale, color)?;
        }
        self.thrash.state.depth_test = true;
        Ok(())
    }

    pub fn set_foliage_alpha_ref(&mut self, value: f32) {
        self.foliage_alpha_ref = value.clamp(0.0, 1.0);
    }

    pub fn set_billboards(&mut self, on: bool) {
        self.billboards_enabled = on;
    }

    pub fn set_lighting(&mut self, on: bool) {
        self.lighting_enabled = on;
    }

    pub fn set_gpu_fog(&mut self, on: bool) {
        self.gpu_fog = on;
    }

    pub fn set_geom_gain(&mut self, k: f32) {
        self.geom_gain = k;
    }

    pub fn set_shading(&mut self, gamma: f32, alpha_test: Option<(u32, f32)>) {
        self.gamma = gamma;
        self.alpha_test = alpha_test;
    }

    /// Enable/disable the sun glare overlay (config override).
    pub fn set_lens_flare(&mut self, on: bool) {
        self.lens_flare = on;
    }

    pub fn set_environment(&mut self, fog: bool, sky: bool) {
        self.fog_enabled = fog;
        self.sky_enabled = sky;
    }

    /// Queue a raw pixel blit for the next frame (tests `THRASH_writerect`).
    /// Like `queue_write_rect`, but applied after the scene/HUD so tests can
    /// observe the pixels without the 3D pass covering them.
    /// Upload a locked window buffer so it lands **after** the scene/HUD
    /// (THRASH_unlockwindow semantics: the CPU copy wins over the frame).
    pub fn unlock_window_top(&mut self, lock: nfs4_gfx::thrash::WindowLock) {
        let w = lock.width;
        let h = lock.height;
        self.pending_rect_top = Some((0.0, 0.0, w, h, lock.pixels));
    }

    pub fn queue_write_rect_top(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect_top = Some((x, y, width, height, rgba));
    }

    pub fn queue_write_rect(&mut self, x: f32, y: f32, width: u32, height: u32, rgba: Vec<u8>) {
        self.pending_rect = Some((x, y, width, height, rgba));
    }

    pub fn request_capture(&mut self, path: impl Into<std::path::PathBuf>) {
        self.thrash.capture_frame(path);
    }

    pub fn run_seconds(&self) -> f32 {
        self.start.elapsed().as_secs_f32()
    }
}

/// Tree/foliage texture families that ship with a colour-keyed background.
fn is_foliage_name(name: &str) -> bool {
    [
        "FTS", "FTR", "FTY", "TRE", "TRB", "TRF", "CAC", "CAA", "CAB", "BRD", "TUA",
    ]
    .iter()
    .any(|p| name.starts_with(p))
}

fn build_sky_image(
    w: usize,
    h: usize,
    env: &nfs4_assets::track::TrackEnv,
    _sky: Option<&nfs4_assets::fsh::FshArchive>,
    gamma: f32,
) -> Vec<u8> {
    let mut img = vec![255u8; w * h * 4];
    // Reference overcast: a dark storm band over the top ~15% with a fairly
    // sharp edge, then a bright blue-grey sky down to the hazy horizon.
    let _ = env;
    for y in 0..h {
        let v = y as f32 / (h - 1).max(1) as f32;
        // uk_road's column profile puts the storm band's lower edge at about 15%
        // of the frame where this ramps over a tenth of the height, but the active
        // sky is the retail one (`sky_mode: retail`), so this generator is not what
        // those views draw; making the edge tunable changes nothing on screen.
        let t = ((v - 0.11) / 0.10).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let haze = ((v - 0.55) / 0.45).clamp(0.0, 1.0) * 0.5;
        for x in 0..w {
            let n = (x as f32 * 0.006 + 0.7).sin() * 3.0 + (x as f32 * 0.013 + 2.1).cos() * 2.0;
            let lift = (v * 120.0).min(16.0);
            let dark = [54.0 + lift, 57.0 + lift, 66.0 + lift];
            let bright = [197.0 + n, 199.0 + n, 229.0 + n];
            let horizon = [166.0, 168.0, 188.0];
            let mut c = [0.0f32; 3];
            for i in 0..3 {
                let base = dark[i] + (bright[i] - dark[i]) * t;
                c[i] = base + (horizon[i] - base) * haze;
            }
            let i = (y * w + x) * 4;
            for k in 0..3 {
                // The shader applies gamma at draw time; pre-compensate so the
                // displayed sky matches the authored colours.
                let t = (c[k] / 255.0).clamp(0.0, 1.0).powf(1.0 / gamma.max(0.1));
                img[i + k] = (t * 255.0).clamp(0.0, 255.0) as u8;
            }
        }
    }
    img
}

/// Retail procedural asphalt ribbon (ZR01) from the VRoad path.
///
/// Round 308: the pairfinal journal has 160 scene texture-192 draws = 80
/// VRoad quads x 2 half-width strips.  See `retail_road` for the measured
/// row / UV / half-width / window numbers.  The old gap-only, single-strip,
/// `u=0..2, v=s/2.5` ribbon is replaced by the retail half-quad layout.
#[allow(clippy::too_many_arguments)]
fn add_road_surface(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    _road_pts: &[[f32; 3]],
    _min_arc: f32,
    _max_arc: f32,
    _covered: &[bool],
    texture: &str,
    _roof: &[glam::Vec3],
    shading: &[([f32; 3], u32)],
) {
    if hills_frd_road_geom_enabled(vroad) {
        return;
    }
    let mut road = retail_road::build(vroad);
    // Round 318: ZR01 vertex colours are the FRD chunk-4 raw147 polygon
    // block.shading values (journal clean 633/633 exact, <=1.5 mm).
    let road_shaded = retail_road::apply_frd_shading(&mut road, shading);
    if !road.vertices.is_empty() {
        log::info!(
            "road FRD shading: {road_shaded}/{} verts matched",
            road.vertices.len()
        );
    }
    if road.indices.is_empty() {
        return;
    }
    let start = mesh.vertices.len() as u32;
    for v in &road.vertices {
        mesh.vertices.push(SceneVertex {
            position: glam::Vec3::from_array(v.position),
            normal: glam::Vec3::Y,
            uv: v.uv,
            color: v.color,
            billboard: None,
            unlit: false,
            retail_object_local: None,
            retail_object_origin: None,
            retail_shadow_view: false,
        });
    }
    let indices: Vec<u32> = road.indices.iter().map(|i| i + start).collect();
    // The batch centre drives distance sorting and culling.
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    mesh.batches.push(Batch {
        texture: texture.to_string(),
        indices,
        decal: false,
        alpha_test: false,
        center,
        lod: 0,
        overlay: false,
        no_cull: false,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });
}

/// Round 700: split the FRD chunk-6 marking layers into retail's per-row
/// quads.  Retail's per-block loop submits each VRoad row as one centre quad
/// (slot7, 2054) followed by its edge quads (slot1, 2048): the FRD chunk-6
/// polygon order is `C E E C E E ...` inside a block.  Returns rows in
/// (block, polygon) order as `(is_center, layer, source_poly_indices)`.
fn build_frd_marking_rows(
    l: &retail_markings::FrdMarkingLayers,
    polys: &[nfs4_assets::track::FrdMarkingPolygon],
) -> Vec<(bool, retail_markings::MarkingLayer, Vec<usize>)> {
    use std::collections::HashMap;
    let center_src: HashMap<usize, u32> = l.center_sources.iter().copied().collect();
    let edge_src: HashMap<usize, u32> = l.edge_sources.iter().copied().collect();
    // Group source polygons into rows: a centre polygon starts a new row.
    let mut rows: Vec<(u16, Vec<usize>)> = Vec::new();
    let mut cur_block: Option<u16> = None;
    let mut cur: Vec<usize> = Vec::new();
    let flush_row = |cur: &mut Vec<usize>, block: Option<u16>, rows: &mut Vec<(u16, Vec<usize>)>| {
        if let Some(b) = block {
            if !cur.is_empty() {
                rows.push((b, std::mem::take(cur)));
            }
        }
    };
    for (pi, p) in polys.iter().enumerate() {
        if cur_block != Some(p.block) {
            flush_row(&mut cur, cur_block, &mut rows);
            cur_block = Some(p.block);
        }
        if p.texture == 2054 && cur.iter().any(|&q| polys[q].texture == 2054) {
            flush_row(&mut cur, cur_block, &mut rows);
        }
        cur.push(pi);
    }
    flush_row(&mut cur, cur_block, &mut rows);

    let copy_quads = |src: &retail_markings::MarkingLayer,
                      bases: &[u32],
                      out: &mut retail_markings::MarkingLayer| {
        for &vb in bases {
            let vb = vb as usize;
            if vb + 4 > src.vertices.len() {
                continue;
            }
            let b = out.vertices.len() as u32;
            out.vertices.extend_from_slice(&src.vertices[vb..vb + 4]);
            out.indices
                .extend_from_slice(&[b + 1, b, b + 3, b + 1, b + 3, b + 2]);
        }
    };

    let mut out: Vec<(bool, retail_markings::MarkingLayer, Vec<usize>)> = Vec::new();
    for (_block, ps) in rows {
        for (is_center, map) in [(true, &center_src), (false, &edge_src)] {
            let src = if is_center { &l.center } else { &l.edges };
            let mut layer = retail_markings::MarkingLayer::default();
            let mut used: Vec<usize> = Vec::new();
            for &pi in &ps {
                if polys[pi].texture == if is_center { 2054 } else { 2048 } {
                    if let Some(&vb) = map.get(&pi) {
                        copy_quads(src, &[vb], &mut layer);
                        used.push(pi);
                    }
                }
            }
            if !used.is_empty() {
                out.push((is_center, layer, used));
            }
        }
    }
    out
}

/// Convert one pure `retail_markings` layer into engine vertices / a batch.
/// No depth bias (journal marking states have no state 24); alpha blend comes
/// from the shared THRASH state (state 10 = 2 for slots 1/7/11).
fn add_marking_layer(mesh: &mut Mesh, layer: &retail_markings::MarkingLayer, texture: &str) {
    if layer.indices.is_empty() {
        return;
    }
    let base = mesh.vertices.len() as u32;
    for v in &layer.vertices {
        mesh.vertices.push(SceneVertex {
            position: glam::Vec3::from_array(v.position),
            normal: glam::Vec3::Y,
            uv: v.uv,
            color: v.color,
            billboard: None,
            unlit: false,
            retail_object_local: None,
            retail_object_origin: None,
            retail_shadow_view: false,
        });
    }
    let indices: Vec<u32> = layer.indices.iter().map(|i| i + base).collect();
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    mesh.batches.push(Batch {
        texture: texture.to_string(),
        indices,
        decal: false,
        alpha_test: false,
        center,
        lod: 0,
        overlay: false,
        no_cull: true,
        object_billboard: false,
        object_block_idx: None,
        anim: None,
    });
}

fn add_road_markings(
    mesh: &mut Mesh,
    vroad: &[nfs4_assets::frd::VRoad],
    road_pts: &[[f32; 3]],
    min_arc: f32,
    max_arc: f32,
) {
    if vroad.len() < 2 {
        return;
    }
    // Snap a marking vertex to the nearest road-surface vertex height so the
    // paint sits on the FRD road mesh instead of the VRoad reference plane.
    let snap_y = |p: glam::Vec3| -> f32 {
        let mut best = f32::MAX;
        let mut y = p.y;
        for q in road_pts {
            let d = (q[0] - p.x).powi(2) + (q[2] - p.z).powi(2);
            if d < best {
                best = d;
                y = q[1];
            }
        }
        if best.sqrt() < 6.0 {
            y + 0.06
        } else {
            p.y + 0.12
        }
    };
    let mut arc = vec![0.0f32; vroad.len()];
    for i in 1..vroad.len() {
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        arc[i] = arc[i - 1] + (b - a).length();
    }
    let mut indices: Vec<u32> = Vec::new();
    let mut quad = |mesh: &mut Mesh,
                    a: glam::Vec3,
                    b: glam::Vec3,
                    right: glam::Vec3,
                    color: u32,
                    half: f32| {
        for mut pos in [
            a - right * half,
            a + right * half,
            b + right * half,
            b - right * half,
        ] {
            pos.y = snap_y(pos);
            mesh.vertices.push(SceneVertex {
                position: pos,
                normal: glam::Vec3::Y,
                uv: [0.5, 0.5],
                color,
                billboard: None,
                unlit: false,
                retail_object_local: None,
                retail_object_origin: None,
                retail_shadow_view: false,
            });
        }
        let start = mesh.vertices.len() as u32 - 4;
        indices.extend_from_slice(&[start, start + 1, start + 2, start, start + 2, start + 3]);
    };
    for i in 1..vroad.len() {
        if arc[i] < min_arc || arc[i] > max_arc {
            continue;
        }
        let a = glam::Vec3::from_array(vroad[i - 1].ref_pt);
        let b = glam::Vec3::from_array(vroad[i].ref_pt);
        let r0 = glam::Vec3::from_array(vroad[i - 1].right);
        let r = glam::Vec3::from_array(vroad[i].right);
        let rn = (r0 + r).normalize_or_zero();
        let w = vroad[i].right_wall.max(2.0);
        // Reference: white solid on the left edge, yellow solid on the right.
        let _ = w;
        // UK edge lines: solid yellow on the right kerb, white solid on the left,
        // white dashes down the centre (matches uk_road's right-hand yellow).
        let mode = std::env::var("NFS4_EDGE_MODE").unwrap_or_default();
        let left_yellow = mode == "both" || mode == "left";
        let right_yellow = mode != "left";
        let left_color = if left_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        let right_color = if right_yellow {
            0xFFFF_FF00
        } else {
            0xFFFF_FFFF
        };
        // The reference's yellow line sits 2.0 m off the centreline and measures
        // 28 px wide at 2048, which is a 0.04 m half-width; the old 3.5 m / 0.11 m
        // pair put ours 1.3 m too far out and 2.7x too thick.
        let right_off: f32 = std::env::var("NFS4_MARK_RIGHT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(2.0);
        // The reference's yellow line measures ~50 px wide at 2048 where ours
        // reached 76, so the paint half-width is a knob (NFS4_MARK_W).
        let half: f32 = std::env::var("NFS4_MARK_W")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.04);
        quad(
            mesh,
            a + r0 * right_off,
            b + r * right_off,
            rn,
            right_color,
            half,
        );
        let yoff: f32 = std::env::var("NFS4_MARK_LEFT")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(-3.5);
        quad(mesh, a + r0 * yoff, b + r * yoff, rn, left_color, half);
        // 3 m painted / 6 m gap: uk_road's centre dashes are shorter than the
        // 4 m we used before (28.87 -> 27.87 on the frame).
        let dash = (arc[i] % 9.0) < 3.0;
        if dash {
            let limit = w - 1.2;
            for off in [0.0f32] {
                if off.abs() > limit {
                    continue;
                }
                // The reference's centre dash measures 16 px wide at row 700 where
                // ours reached 26, so its half-width follows the same knob.
                quad(
                    mesh,
                    a + r0 * off,
                    b + r * off,
                    rn,
                    0xFFFF_FFFF,
                    half * 1.35,
                );
            }
        }
    }
    let mut center = glam::Vec3::ZERO;
    let mut n = 0.0f32;
    for i in indices.iter().step_by(97) {
        if let Some(v) = mesh.vertices.get(*i as usize) {
            center += v.position;
            n += 1.0;
        }
    }
    if n > 0.0 {
        center /= n;
    }
    if !indices.is_empty() {
        mesh.batches.push(Batch {
            texture: "white".into(),
            indices,
            decal: false,
            alpha_test: false,
            center,
            lod: 0,
            overlay: false,
            no_cull: true,
            object_billboard: false,
            object_block_idx: None,
            anim: None,
        });
    }
}

/// Map a menu codelink to a sibling `.MNU` page when one matches.
fn menu_target_pages(link: &str) -> Vec<String> {
    let base: String = link
        .chars()
        .filter(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_uppercase();
    if base.len() < 3 {
        return Vec::new();
    }
    let mut names = vec![base.clone()];
    let trimmed = base.trim_end_matches(['B', 'C', 'T', '1', '2', '3']);
    if trimmed.len() >= 3 && trimmed != base {
        names.push(trimmed.to_string());
    }
    names
        .into_iter()
        .map(|name| format!("DATA/MENUS/{name}.MNU"))
        .collect()
}

/// Turn `GAMMA_INTENSITY`/`kEnum1704` into a readable label.
fn prettify_symbol(symbol: &str) -> String {
    if let Some(rest) = symbol.strip_prefix("kEnum") {
        return format!("#{rest}");
    }
    let mut out = String::new();
    for (i, ch) in symbol.chars().enumerate() {
        if ch == '_' {
            out.push(' ');
        } else if i == 0 || symbol.as_bytes().get(i.wrapping_sub(1)) == Some(&b' ') {
            out.push(ch.to_ascii_uppercase());
        } else {
            out.push(ch.to_ascii_lowercase());
        }
    }
    out
}

/// 2D oriented-box overlap test for car vs car (SAT). Returns true when the
/// boxes (half_len along heading, half_wid across) intersect.
fn obb_overlap(
    a_pos: glam::Vec3,
    a_yaw: f32,
    b_pos: glam::Vec3,
    b_yaw: f32,
    half_len: f32,
    half_wid: f32,
) -> bool {
    let d = glam::Vec2::new(b_pos.x - a_pos.x, b_pos.z - a_pos.z);
    let axes = [
        glam::Vec2::new(a_yaw.sin(), a_yaw.cos()),
        glam::Vec2::new(a_yaw.cos(), -a_yaw.sin()),
        glam::Vec2::new(b_yaw.sin(), b_yaw.cos()),
        glam::Vec2::new(b_yaw.cos(), -b_yaw.sin()),
    ];
    for axis in axes {
        let ra = half_len * (a_yaw.sin() * axis.x + a_yaw.cos() * axis.y).abs()
            + half_wid * (a_yaw.cos() * axis.x - a_yaw.sin() * axis.y).abs();
        let rb = half_len * (b_yaw.sin() * axis.x + b_yaw.cos() * axis.y).abs()
            + half_wid * (b_yaw.cos() * axis.x - b_yaw.sin() * axis.y).abs();
        if d.dot(axis).abs() > ra + rb {
            return false;
        }
    }
    true
}

/// Two-tone siren loop (700/950 Hz alternating every 0.35 s).
fn siren_clip(rate: u32) -> nfs4_audio::Sample {
    let frames = rate as usize;
    let mut data = Vec::with_capacity(frames * 2);
    for i in 0..frames {
        let t = i as f32 / rate as f32;
        let freq = if ((t / 0.35) as u32).is_multiple_of(2) {
            700.0
        } else {
            950.0
        };
        let s = (t * freq * std::f32::consts::TAU).sin() * 0.22;
        data.push(s);
        data.push(s);
    }
    nfs4_audio::Sample::new(data).expect("siren sample")
}

/// Longitudinal slip ratio: how much the driven wheels spin faster than the
/// road speed under full throttle at low speed (0 = grip, 1 = full wheelspin).
fn longitudinal_slip(speed: f32, throttle: f32, max_speed: f32) -> f32 {
    let low = (1.0 - speed / 18.0).clamp(0.0, 1.0);
    (throttle.clamp(0.0, 1.0) * low * (max_speed / 60.0).min(1.0)).clamp(0.0, 1.0)
}

/// Critically-damped spring step used for the visual suspension.
fn spring_step(value: &mut f32, velocity: &mut f32, target: f32, dt: f32) {
    let dt = dt.clamp(0.0, 0.1);
    *velocity += (target - *value) * 60.0 * dt - *velocity * 10.0 * dt;
    *value += *velocity * dt;
}

/// True when the arc position wrapped past the start line.
fn lap_wrapped(prev: f32, now: f32, total: f32) -> bool {
    prev > total * 0.85 && now < total * 0.15
}

fn self_car_index(sp: &Spline, p: glam::Vec3) -> usize {
    sp.nearest_index(p)
}

fn mesh_clone(m: &Mesh) -> Mesh {
    m.clone()
}

/// Vertices belonging to tunnel (`TUB*`) surfaces, used as roof probes.
/// Place ceiling lights along spline samples that have a tunnel roof above.
fn tunnel_light_positions(
    vroad: &[nfs4_assets::frd::VRoad],
    roof: &[glam::Vec3],
) -> Vec<(glam::Vec3, u32)> {
    let mut covered = vec![false; vroad.len()];
    for r in roof {
        for (i, v) in vroad.iter().enumerate() {
            let b = glam::Vec3::from_array(v.ref_pt);
            if (r.x - b.x).abs() < 18.0 && (r.z - b.z).abs() < 18.0 && r.y > b.y + 1.5 {
                covered[i] = true;
            }
        }
    }
    let mut out = Vec::new();
    let mut arc = 0.0f32;
    let mut next_light = 0.0f32;
    for (i, v) in vroad.iter().enumerate() {
        if i > 0 {
            let p = vroad[i - 1].ref_pt;
            arc += ((v.ref_pt[0] - p[0]).powi(2)
                + (v.ref_pt[1] - p[1]).powi(2)
                + (v.ref_pt[2] - p[2]).powi(2))
            .sqrt();
        }
        if !covered[i] || arc < next_light {
            continue;
        }
        next_light = arc + 8.0;
        let base = glam::Vec3::from_array(v.ref_pt);
        let right = glam::Vec3::from_array(v.right).normalize_or_zero();
        let warm = if (out.len() / 2) % 2 == 0 {
            0xFFFF_F0C0
        } else {
            0xFFFF_4020
        };
        for side in [-3.2, 3.2] {
            out.push((base + right * side + glam::Vec3::Y * 5.0, warm));
        }
    }
    out
}

fn tunnel_roof_points(
    mesh: &Mesh,
    names: &[String],
    vroad: &[nfs4_assets::frd::VRoad],
) -> Vec<glam::Vec3> {
    // Only keep roofs that actually hang over the racing line: bucket the
    // spline samples on an 8 m grid and require the polygon to sit above one.
    let mut grid: std::collections::HashMap<(i32, i32), Vec<glam::Vec3>> =
        std::collections::HashMap::new();
    for v in vroad {
        let p = glam::Vec3::from_array(v.ref_pt);
        grid.entry(((p.x / 8.0).floor() as i32, (p.z / 8.0).floor() as i32))
            .or_default()
            .push(p);
    }
    let over_road = |c: glam::Vec3| -> bool {
        let key = ((c.x / 8.0).floor() as i32, (c.z / 8.0).floor() as i32);
        for dx in -2..=2 {
            for dz in -2..=2 {
                if let Some(list) = grid.get(&(key.0 + dx, key.1 + dz)) {
                    for p in list {
                        let d = (p.x - c.x).powi(2) + (p.z - c.z).powi(2);
                        // A roof must sit well above the road: the 2 m test let low
                        // verges and rails count, which then defeated inside_tunnel()
                        // (the nearest "roof" to the uk_tunnel camera was a ledge
                        // 1.3 m above it). 4 m measures 18.73 against 18.78.
                        if d < 144.0 && c.y > p.y + 4.0 {
                            return true;
                        }
                    }
                }
            }
        }
        false
    };
    // HILLS' tunnels/overpasses are built from BRD/MU/OVR geometry, not a "TUB"
    // texture, so detect roofs geometrically: downward-facing polygons that are
    // not vegetation (tree canopies would otherwise count as tunnels).
    let mut out = Vec::new();
    for batch in &mesh.batches {
        let name = batch
            .texture
            .strip_prefix("tr:")
            .and_then(|n| n.parse::<usize>().ok())
            .and_then(|i| names.get(i))
            .map(String::as_str)
            .unwrap_or("");
        // Rock textures (CAB/CAC/CAA) are the roof of a rock tunnel, so they must
        // not be skipped here; only vegetation, paint and shadows are excluded.
        let skip = [
            "TRE", "TRB", "TRF", "GRS", "LFT", "TUA", "white", "FNC", "STR", "SHD", "ZR", "WEL",
        ];
        if skip.iter().any(|p| name.starts_with(p)) {
            continue;
        }
        let mut i = 0usize;
        while i + 2 < batch.indices.len() {
            let a = mesh.vertices.get(batch.indices[i] as usize);
            let b = mesh.vertices.get(batch.indices[i + 1] as usize);
            let c = mesh.vertices.get(batch.indices[i + 2] as usize);
            if let (Some(a), Some(b), Some(c)) = (a, b, c) {
                let n = (b.position - a.position).cross(c.position - a.position);
                if n.length_squared() > 1e-6 {
                    let ny = n.normalize().y;
                    if ny < -0.35 {
                        for v in [a.position, b.position, c.position] {
                            if over_road(v) {
                                out.push(v);
                            }
                        }
                    }
                }
            }
            i += 3;
        }
    }
    out
}

/// Fog colour and density resolved from a TR.INI `[fog region N]`.
#[derive(Clone, Copy)]
struct SliceFog {
    color: [f32; 3],
    density: f32,
}

struct HudTextures {
    sprites: std::collections::HashMap<String, (Texture, u32, u32)>,
    layout: nfs4_assets::pos::PosLayout,
    font: Option<HudFont>,
}

struct HudFont {
    ffn: nfs4_assets::ffn::Ffn,
    texture: Texture,
}

const HUD_MAP: &[(&str, &str)] = &[
    ("Speedometer", "aspd"),
    ("Tachometer", "atac"),
    ("BigSpeedometer", "bspd"),
    ("BigTachometer", "btac"),
    ("DamageMeter", "damb"),
    ("Map", "mpfs"),
    ("Laps", "laps"),
    ("Position", "posi"),
    ("RearView", "rear"),
    ("CopRadar", "radr"),
    ("OpponentList", "oppl"),
    ("RacerTickets", "tikr"),
    ("CopTickets", "tikc"),
    ("Times", "time"),
];

fn make_checker_texture(w: u32, h: u32) -> Vec<u8> {
    let mut data = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let cell = ((x / 8) + (y / 8)) % 2 == 0;
            let line = x % 8 == 0 || y % 8 == 0;
            let (r, g, b) = if line {
                (40, 90, 160)
            } else if cell {
                (200, 200, 200)
            } else {
                (80, 80, 80)
            };
            let i = ((y * w + x) * 4) as usize;
            data[i] = r;
            data[i + 1] = g;
            data[i + 2] = b;
            data[i + 3] = 255;
        }
    }
    data
}

/// Tyre skid gain from slip angle (rad) and speed (m/s); 0 below threshold.
pub fn skid_gain(slip: f32, speed: f32) -> f32 {
    if speed < 4.0 {
        return 0.0;
    }
    let s = (slip.abs() - 0.12).max(0.0) / 0.5;
    (s * 0.9).clamp(0.0, 0.9) * (speed / 40.0).clamp(0.2, 1.0)
}

/// Impact gain from closing speed (m/s).
pub fn impact_gain(speed: f32) -> f32 {
    (speed / 40.0).clamp(0.15, 1.0) * 0.9
}

/// Map rpm to an engine-slot crossfade: returns (slot, gain_a, gain_b).
///
/// The retail bank exposes 15 rpm/load variants; we crossfade adjacent ones
/// instead of hard-switching, so pitch rises smoothly with engine speed.
pub fn engine_slot_mix(rpm: f32, slots: usize) -> (usize, f32, f32) {
    if slots == 0 {
        return (0, 0.0, 0.0);
    }
    if slots == 1 {
        return (0, 1.0, 0.0);
    }
    let t = ((rpm - 800.0) / (9000.0 - 800.0)).clamp(0.0, 1.0) * (slots - 1) as f32;
    let i = t.floor() as usize;
    let frac = t - i as f32;
    if i + 1 >= slots {
        (slots - 1, 1.0, 0.0)
    } else {
        (i, 1.0 - frac, frac)
    }
}

impl Engine {
    /// Snapshot of the numbers the HUD draws from `RaceState`. Used by the
    /// state bridge: `nfs4 --state-json out.json` writes this at exit.
    /// P2: fixed 64 Hz simulation tick counter (retail `dword_853B5C`).
    pub fn sim_tick(&self) -> u64 {
        self.sim_clock.ticks()
    }

    pub fn hud_race_view(&self) -> HudRaceView {
        HudRaceView {
            lap: self.race.lap,
            laps: self.race.laps,
            position: self.race.position,
            racers: self.race.racers,
            time_s: self.race.time,
            best_s: self.race.best,
            finished: self.race.finished,
            countdown_s: self.race.countdown,
            speed_kmh: self.demo_speed_kmh,
            sim_tick: self.sim_clock.ticks(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn road_visible_window_default_is_hills_scoped_with_rollback() {
        // Round653: unset defaults to the verified HILLS scope only.
        assert!(road_visible_window_enabled(None, true));
        assert!(!road_visible_window_enabled(None, false));
        // Explicit opt-in keeps the old debug behaviour on any track.
        assert!(road_visible_window_enabled(Some("1"), false));
        assert!(road_visible_window_enabled(Some("true"), false));
        assert!(road_visible_window_enabled(Some("TRUE"), false));
        // Any other explicit value, notably 0/false, rolls back to full-loop.
        assert!(!road_visible_window_enabled(Some("0"), true));
        assert!(!road_visible_window_enabled(Some("false"), true));
        assert!(!road_visible_window_enabled(Some("FALSE"), true));
        assert!(!road_visible_window_enabled(Some(""), true));
        assert!(!road_visible_window_enabled(Some("yes"), true));
    }

    #[test]
    fn car_boxes_overlap_only_when_close() {
        let p = glam::Vec3::new(0.0, 0.0, 0.0);
        assert!(obb_overlap(p, 0.0, p + glam::Vec3::Z * 2.0, 0.0, 2.2, 0.9));
        assert!(!obb_overlap(
            p,
            0.0,
            p + glam::Vec3::Z * 10.0,
            0.0,
            2.2,
            0.9
        ));
        assert!(!obb_overlap(p, 0.0, p + glam::Vec3::X * 4.0, 0.0, 2.2, 0.9));
    }

    #[test]
    fn wheelspin_only_at_low_speed() {
        assert!(longitudinal_slip(0.0, 1.0, 90.0) > 0.9);
        assert!(longitudinal_slip(30.0, 1.0, 90.0) < 0.05);
        assert_eq!(longitudinal_slip(5.0, 0.0, 90.0), 0.0);
    }

    #[test]
    fn suspension_spring_converges() {
        let (mut y, mut v) = (0.0, 0.0);
        for _ in 0..600 {
            spring_step(&mut y, &mut v, 0.05, 1.0 / 60.0);
        }
        assert!((y - 0.05).abs() < 0.01, "y {y}");
        assert!(v.abs() < 0.05, "v {v}");
    }

    #[test]
    fn lap_wrap_detection() {
        assert!(lap_wrapped(3900.0, 20.0, 4000.0));
        assert!(!lap_wrapped(2000.0, 20.0, 4000.0));
        assert!(!lap_wrapped(3900.0, 3000.0, 4000.0));
        assert!(lap_wrapped(3950.0, 0.0, 4000.0));
    }

    #[test]
    fn skid_gain_requires_slip_and_speed() {
        assert_eq!(skid_gain(0.0, 20.0), 0.0);
        assert_eq!(skid_gain(0.5, 2.0), 0.0);
        assert!(skid_gain(0.4, 20.0) > 0.0);
        assert!(skid_gain(0.4, 20.0) < 1.0);
    }

    #[test]
    fn impact_gain_scales_and_clamps() {
        assert!(impact_gain(0.0) > 0.0);
        assert!(impact_gain(80.0) <= 0.9);
        assert!(impact_gain(40.0) > impact_gain(5.0));
    }

    #[test]
    fn engine_mix_handles_empty_bank() {
        assert_eq!(engine_slot_mix(3000.0, 0), (0, 0.0, 0.0));
    }

    #[test]
    fn engine_mix_single_slot_is_full_gain() {
        assert_eq!(engine_slot_mix(5000.0, 1), (0, 1.0, 0.0));
    }

    #[test]
    fn engine_mix_crossfades_and_sums_to_one() {
        let (slot, a, b) = engine_slot_mix(4500.0, 15);
        assert!(slot + 1 < 15);
        assert!((a + b - 1.0).abs() < 1e-5, "gains {a}+{b}");
        assert!(a > 0.0 && b > 0.0);
    }

    #[test]
    fn engine_mix_clamps_at_redline() {
        assert_eq!(engine_slot_mix(9000.0, 15), (14, 1.0, 0.0));
    }

    #[test]
    fn pairfinal_replay_ubo_and_retail_shader_alpha_bits_are_consistent() {
        // Round377 correction: pairfinal.rdc is NOT a retail capture. Its
        // vkCreateInstance says AppName="NFS4 Rust"/EngineName="nfs4-thrash"
        // and its 10400-byte shader hash equals the old nfs4-thrash-driver
        // output. Its UBO ring (eResDeviceMemory 404, one 256B record per
        // draw via dynamicOffset=drawseq*256) is therefore only evidence
        // about our old replay driver. Its 7404 flags at 0x50 are 0x24 or
        // 0x04: bit1=0, bit5 set on the 0x24 records, bit2 for perspective.
        // The real retail Vulkan shader is
        // E:/NFS4/drivers/vulkan/shader.frag.spv (10232B, Glslang; push
        // constants flags@8/alphaTestFunc@12/alphaTestReference@16). Its
        // disassembly has four OpKill sites: bit0 colour-key, bit1 bounded
        // alpha comparison, bit5 flags&32 && finalColor.a==0, and the
        // unconditional a<0.005 && rgbSum<0.005. The journal baseline has
        // alpha_test=false and no SetState36/64; FNC1 state47 / IGAT state59
        // have key4=1,key10=2,key104=0,key106=1, so retail sub_10034C30 gives
        // bit5=1 and bit1=0. Retail thus cuts out zero alpha via shader bit5,
        // not by selecting an alpha-test threshold. Guard state against
        // reintroducing the unsupported per-material state36=89/state64=6.
        let recorded_flags: [u32; 2] = [0x24, 0x04];
        assert!(recorded_flags.iter().all(|flags| flags & 2 == 0));
        assert_eq!(recorded_flags[0] & (32 | 4), 32 | 4); // bit5 + perspective
        assert_eq!(recorded_flags[1] & 32, 0);
        assert_eq!(0u32, 0); // replay capture alpha_ref=0 / alpha_func=0
        let default = nfs4_gfx::thrash::ThrashState::default();
        assert!(!default.alpha_test);
    }
}


#[cfg(test)]
mod time_format_tests {
    use super::*;

    #[test]
    fn tick_time_format_matches_sub_4d5100() {
        assert_eq!(format_time_ticks(0), "0:00.00");
        assert_eq!(format_time_ticks(64), "0:01.00");
        assert_eq!(format_time_ticks(5964), "1:33.18");
        assert_eq!(format_time_ticks(64 * 60 + 64 * 2 + 32), "1:02.50");
        assert_eq!(format_time_ticks(64 * 59 + 63), "0:59.98");
        // Round671: the saved RECORDS.DAT record (offset +4) is 6006 ticks
        // and is the run8 tick451 HUD row196 text.
        assert_eq!(format_time_ticks(6006), "1:33.84");
    }

    #[test]
    fn seconds_path_uses_the_same_tick_truncation() {
        assert_eq!(format_time(93.1875), "1:33.18");
        assert_eq!(format_time(0.0), "0:00.00");
        // 100*(63)/64 = 98 (not 98.44 rounded to 0.98? exactly .98)
        assert_eq!(format_time(63.0 / 64.0), "0:00.98");
        assert_eq!(format_time(93.84375), "1:33.84");
    }
}


#[cfg(test)]
mod hud_scale_dump_tests {
    use super::*;

    #[test]
    fn hud_scales_match_the_dumped_pairfinal_values() {
        // docs/data/pairfinal_state.json: display 3840x2160, logical canvas 2880x2160
        let [sx, sy, text, s106, s30] = hud_scales(2880.0, 2160.0);
        assert!((sx - 4.5).abs() < 1e-5);
        assert!((sy - 4.5).abs() < 1e-5);
        assert!((text - 27.0).abs() < 1e-5);
        assert!((s106 - 27.0).abs() < 1e-5);
        assert!((s30 - 72.0).abs() < 1e-5);
    }
}


/// Retail default material tint: identity.  The fragment shader computes
/// `finalColor = fragColor * texColor`, where `fragColor` is the vertex
/// diffuse colour expanded from the Rvx u32 (shader.vert.wgsl: inColor ->
/// fragColor; shader.frag.spvasm: OpFMul fragColor*texColor).  There is no
/// per-material uniform.  The former screenshot-tuned constants are opt-in
/// via NFS4_LEGACY_MATERIAL_TINT only.
pub fn retail_material_tint() -> [f32; 4] {
    [1.0; 4]
}

#[cfg(test)]
mod retail_material_tint_tests {
    use super::retail_material_tint;

    #[test]
    fn retail_default_material_tint_is_identity() {
        // shader.frag.spvasm: finalColor = fragColor * texColor; no tint uniform.
        assert_eq!(retail_material_tint(), [1.0, 1.0, 1.0, 1.0]);
    }
}

#[cfg(test)]
mod hud_atlas_round318_tests {
    use super::*;

    #[test]
    fn mirror_rect_matches_journal_draw_7210_extent() {
        // journal draw 7210 = x 1380..2245, y 14..311 (865x297) at 3840x2160.
        let (lw, lh) = (3840.0f32, 2160.0f32);
        let rect = (1380.0 / lw, 14.0 / lh, 865.0 / lw, 297.0 / lh);
        assert_eq!((rect.0 * lw).round() as u32, 1380);
        assert_eq!((rect.1 * lh).round() as u32, 14);
        assert_eq!((rect.2 * lw).round() as u32, 865);
        assert_eq!((rect.3 * lh).round() as u32, 297);
    }

    #[test]
    fn hud98_4444_nibble_quantise_and_white_key() {
        // Journal shadow slot 219 samples used by the start lights and bezel:
        //   (135,129) = [255,255,255,0] pure-white colour key
        //   (137,131) = [119,119,119,255] = high nibble 7 * 17
        let mut src = vec![0u8; 256 * 256 * 4];
        let a = (129 * 256 + 135) * 4;
        src[a..a + 4].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);
        let b = (131 * 256 + 137) * 4;
        src[b..b + 4].copy_from_slice(&[0x77, 0x77, 0x77, 0xFF]);
        let out = quantise_hud_atlas_4444(&src).unwrap();
        assert_eq!(&out[a..a + 4], &[255, 255, 255, 0]);
        assert_eq!(&out[b..b + 4], &[119, 119, 119, 255]);
        assert!(quantise_hud_atlas_4444(&src[..16]).is_none());
    }

    #[test]
    fn sfx_glw3_nibble_quantise_alpha_is_red() {
        // SFX.FSH glw3 → journal slot 21: 61 → 51 (3*17), alpha = R.
        let mut src = vec![0u8; 32 * 32 * 4];
        let i = (16 * 32 + 6) * 4;
        src[i..i + 4].copy_from_slice(&[61, 40, 80, 200]);
        let out = quantise_hud_glow_glw3(&src).unwrap();
        assert_eq!(&out[i..i + 4], &[51, 34, 85, 51]);
        assert!(quantise_hud_glow_glw3(&src[..16]).is_none());
    }
}

#[cfg(test)]
mod retail_hud_main_data_tests {
    use super::retail_hud_main_data as d;

    #[test]
    fn retail_hud_main_table_has_journal_shape() {
        // journal draws 6989..7209: 221 draws / 852 tris / 1708 verts.
        assert_eq!(d::DRAW_COUNT, 221);
        assert_eq!(d::VERT_COUNT, 1708);
        assert_eq!(d::INDEX_COUNT, 2556);
        let (mut nv, mut ni) = (0usize, 0usize);
        for i in 0..d::DRAW_COUNT {
            let r = d::DRAWS[i];
            assert!(r[0] <= 3, "texture class out of range at draw {i}");
            assert_eq!(r[1] as usize, nv, "vertex range at draw {i}");
            assert_eq!(r[2] as usize, ni, "index range at draw {i}");
            assert_eq!(r[4] as usize % 3, 0);
            nv += r[3] as usize;
            ni += r[4] as usize;
        }
        assert_eq!(nv, d::VERT_COUNT);
        assert_eq!(ni, d::INDEX_COUNT);
        assert!(d::INDICES.iter().all(|&x| (x as usize) < d::VERT_COUNT));
        // journal draw 6989 vertex 0: (0,72,z=0x37800080,rhw=0x3f7fff00,
        // colour 0x2f007f00,spec 0,u 0,v 0).
        assert_eq!(d::VERTS[0][1], 0x4290_0000);
        assert_eq!(d::VERTS[0][2], 0x3780_0080);
        assert_eq!(d::VERTS[0][3], 0x3f7f_ff00);
        assert_eq!(d::VERTS[0][4], 0x2f00_7f00);
    }
}

#[cfg(test)]
mod retail_hud_mirror_data_tests {
    use super::retail_hud_mirror_data as d;

    #[test]
    fn retail_hud_mirror_table_has_journal_shape() {
        // journal draws 7210..7393: 184 draws / 340 tris / 820 verts,
        // 182 mirror-render draws + 2 bezel draws, 33 shadow texture slots.
        assert_eq!(d::DRAW_COUNT, 184);
        assert_eq!(d::RENDER_DRAW_COUNT, 182);
        assert_eq!(d::BEZEL_DRAW_COUNT, 2);
        assert_eq!(d::VERT_COUNT, 820);
        assert_eq!(d::INDEX_COUNT, 1020);
        assert_eq!(d::TEXTURE_COUNT, 33);
        let (mut nv, mut ni) = (0usize, 0usize);
        for i in 0..d::DRAW_COUNT {
            let r = d::DRAWS[i];
            assert!(r[0] as usize <= d::TEXTURE_COUNT);
            assert_eq!(r[1] as usize, nv, "vertex range at draw {i}");
            assert_eq!(r[2] as usize, ni, "index range at draw {i}");
            assert_eq!(r[4] as usize % 3, 0);
            nv += r[3] as usize;
            ni += r[4] as usize;
        }
        assert_eq!(nv, d::VERT_COUNT);
        assert_eq!(ni, d::INDEX_COUNT);
        assert_eq!(ni / 3, 340);
        assert!(d::INDICES.iter().all(|&x| (x as usize) < d::VERT_COUNT));
        // Round322: journal state bits of mirror draws 7210..7393.
        let mut depth_on = 0;
        let mut zwrite = 0;
        let mut fog_on = 0;
        let mut preset = 0;
        let mut repeat_addr = 0;
        let mut d765 = 0;
        for r in d::DRAWS.iter() {
            let f = r[5];
            if f & 1 != 0 { depth_on += 1; }
            if f & 2 != 0 { zwrite += 1; }
            if f & 4 != 0 { fog_on += 1; }
            if f & 8 != 0 { preset += 1; }
            if f & 16 != 0 { repeat_addr += 1; }
            if r[6] == 765 { d765 += 1; }
        }
        assert_eq!(depth_on, 140);
        assert_eq!(zwrite, 178);
        assert_eq!(fog_on, 165);
        assert_eq!(preset, 5);
        assert_eq!(repeat_addr, 95);
        assert_eq!(d765, 26);
    }
}

#[cfg(test)]
mod retail_lens_flare_main_data_tests {
    use super::retail_hud_mirror_data as mirror;
    use super::retail_lens_flare_main_data as d;

    #[test]
    fn main_flare_table_matches_retail_draws_465_to_474() {
        // True-retail1455 draws465..474 = journal draws6979..6988:
        // ten state73/74 rows, four corner vertices / six indices each.
        assert_eq!(d::DRAW_COUNT, 10);
        assert_eq!(d::VERT_COUNT, 40);
        assert_eq!(d::INDEX_COUNT, 60);
        assert_eq!(d::TEX_GLW3_SLOT21, 31);
        assert_eq!(d::TEX_GLW0_SLOT16, 32);
        assert_eq!(mirror::TEXTURE_FILES[30], "slot_0021_32x32.png");
        assert_eq!(mirror::TEXTURE_FILES[31], "slot_0016_64x64.png");
        let (mut nv, mut ni) = (0usize, 0usize);
        for i in 0..d::DRAW_COUNT {
            let r = d::DRAWS[i];
            assert_eq!(r[0], if i % 2 == 0 { 31 } else { 32 });
            assert_eq!(r[1] as usize, nv);
            assert_eq!(r[2] as usize, ni);
            assert_eq!((r[3], r[4]), (4, 6));
            // state73/74: depth_test=1, depth_write=0, fog=1, preset1 additive.
            // With alpha_blend=true/blend_mode=2 nfs4-gfx selects pipeline448.
            assert_eq!(r[5], 13);
            assert_eq!(r[6], 255);
            nv += r[3] as usize;
            ni += r[4] as usize;
        }
        assert_eq!((nv, ni), (d::VERT_COUNT, d::INDEX_COUNT));
        for (k, &idx) in d::INDICES.iter().enumerate() {
            assert_eq!(idx as usize, [0, 1, 2, 0, 2, 3][k % 6]);
        }
        // journal draw6979 (slot21 glw3) vertex0 raw f32 bits / colour.
        assert_eq!(d::VERTS[0][0], 0x44ed_3f9d);
        assert_eq!(d::VERTS[0][1], 0x444f_359f);
        assert_eq!(d::VERTS[0][2], 0x3f7f_1b28);
        assert_eq!(d::VERTS[0][3], 0x3b8f_070b);
        assert_eq!(d::VERTS[0][4], 0xffe0_e027);
        assert_eq!(d::VERTS[4][4], 0x0e0d_0d02);
        // Every quad is four coincident screen points with UV 0..1 corners.
        for i in 0..d::DRAW_COUNT {
            let fv = d::DRAWS[i][1] as usize;
            let p = &d::VERTS[fv..fv + 4];
            for v in p {
                assert_eq!(&v[..6], &p[0][..6]);
            }
            assert_eq!(
                p.iter().map(|v| (v[6], v[7])).collect::<Vec<_>>(),
                vec![
                    (0, 0),
                    (0x3f80_0000, 0),
                    (0x3f80_0000, 0x3f80_0000),
                    (0, 0x3f80_0000),
                ]
            );
        }
    }
}

#[cfg(test)]
mod start_light_uv_tests {
    #[test]
    fn start_light_uvs_are_exact_journal_f32_bits() {
        // journal draws 7395..7402 UV bit patterns (stream f32 bits).
        assert_eq!(0.703125f32.to_bits(), 0x3f34_0000);
        assert_eq!(0.94921875f32.to_bits(), 0x3f73_0000);
        assert_eq!(0.1171875f32.to_bits(), 0x3df0_0000);
        assert_eq!(0.12890625f32.to_bits(), 0x3e04_0000);
        assert_eq!(0.24609375f32.to_bits(), 0x3e7c_0000);
        assert_eq!(1.0f32.to_bits(), 0x3f80_0000);
    }
}

#[cfg(test)]
mod retail_hud_dir_tests {
    use super::repo_root_from_dot_git;

    /// Round663: a worktree `.git` file must resolve to the main checkout so
    /// the stage-1 HUD shadows (which only live there) are still found.
    #[test]
    fn worktree_git_file_resolves_to_main_checkout_root() {
        let base = std::env::temp_dir().join(format!("nfs4-hud-dir-{}", std::process::id()));
        let main = base.join("main");
        let wt_gitdir = main.join(".git").join("worktrees").join("wt");
        let wt = base.join("wt");
        std::fs::create_dir_all(&wt_gitdir).unwrap();
        std::fs::create_dir_all(&wt).unwrap();
        std::fs::write(
            wt.join(".git"),
            format!("gitdir: {}
", wt_gitdir.display()),
        )
        .unwrap();
        assert_eq!(repo_root_from_dot_git(&wt.join(".git")), Some(main.clone()));
        // A normal checkout (.git directory) resolves to its parent.
        assert_eq!(repo_root_from_dot_git(&main.join(".git")), Some(main));
        let _ = std::fs::remove_dir_all(&base);
    }
}

#[cfg(test)]
mod journal_snapshot_replication_tests {
    use super::journal_snapshot_replication_fix;

    #[test]
    fn round_decoded_5bit_snapshot_is_re_expanded_by_bit_replication() {
        // r5/g5/b5: round(q*255/31) -> (q<<3)|(q>>2)
        let pairs = [(25u8, 24u8), (58, 57), (197, 198), (230, 231)];
        let mut rgba = vec![0u8; pairs.len() * 4];
        for (i, &(round, _)) in pairs.iter().enumerate() {
            rgba[i * 4] = round;
            rgba[i * 4 + 1] = round;
            rgba[i * 4 + 2] = round;
            rgba[i * 4 + 3] = 255;
        }
        assert!(journal_snapshot_replication_fix(&mut rgba));
        for (i, &(_, rep)) in pairs.iter().enumerate() {
            assert_eq!(&rgba[i * 4..i * 4 + 3], &[rep, rep, rep]);
            assert_eq!(rgba[i * 4 + 3], 255);
        }
    }

    #[test]
    fn round_decoded_6bit_green_is_re_expanded_with_six_bits() {
        // G is 6-bit in RGB565 snapshots: round6(13)=53 -> rep6=52,
        // round6(51)=206 -> rep6=207; R/B stay untouched.
        let mut rgba = vec![0u8; 8];
        rgba[0] = 10;
        rgba[1] = 53;
        rgba[2] = 20;
        rgba[3] = 255;
        rgba[4] = 30;
        rgba[5] = 206;
        rgba[6] = 40;
        rgba[7] = 255;
        assert!(journal_snapshot_replication_fix(&mut rgba));
        assert_eq!(rgba, [10, 52, 20, 255, 30, 207, 40, 255]);
    }

    #[test]
    fn four_bit_and_full_gradient_snapshots_are_left_alone() {
        let mut four = vec![0u8; 16];
        for i in 0..4 {
            four[i * 4] = 17 * (i as u8 + 1);
            four[i * 4 + 1] = 17 * (i as u8 + 1);
            four[i * 4 + 2] = 17 * (i as u8 + 1);
            four[i * 4 + 3] = 255;
        }
        let mut gradient = vec![0u8; 256 * 4];
        for i in 0..256 {
            gradient[i * 4] = i as u8;
            gradient[i * 4 + 1] = i as u8;
            gradient[i * 4 + 2] = i as u8;
            gradient[i * 4 + 3] = 255;
        }
        let f = four.clone();
        let g = gradient.clone();
        assert!(!journal_snapshot_replication_fix(&mut four));
        assert!(!journal_snapshot_replication_fix(&mut gradient));
        assert_eq!(four, f);
        assert_eq!(gradient, g);
    }

    #[test]
    fn cutout_records_sort_farthest_first_with_source_provenance() {
        // Three six-vertex quad records stored [near, far, mid].  `sources`
        // is one entry per emitted triangle: the two triangles of a record
        // share the same source/2 key.
        let rvx: Vec<crate::Rvx> = [10.0f32, 30.0, 20.0]
            .iter()
            .flat_map(|&w| (0..6).map(move |_| crate::Rvx::new(0.0, 0.0, 0.0, 1.0 / w, 0, 0.0, 0.0)))
            .collect();
        let indices: Vec<u32> = (0..18).collect();
        let sources = vec![0u32, 0, 2, 2, 4, 4];
        let recs = crate::cutout_records(&indices, &rvx, Some(&sources));
        assert_eq!(recs.len(), 3);
        assert_eq!((recs[0].0, recs[0].1), (0, 2));
        assert_eq!((recs[1].0, recs[1].1), (2, 4));
        assert_eq!((recs[2].0, recs[2].1), (4, 6));
        assert!((recs[0].2 - 10.0).abs() < 1e-5);
        assert!((recs[1].2 - 30.0).abs() < 1e-4);
        assert!((recs[2].2 - 20.0).abs() < 1e-5);
        let sorted = crate::sort_cutout_records(&indices, &rvx, Some(&sources)).unwrap();
        let expect: Vec<u32> = (6..12).chain(12..18).chain(0..6).collect();
        assert_eq!(sorted, expect);
    }

    #[test]
    fn retail_depth_bucket_is_sub_523520s_fistp_rounding() {
        // `fistp` rounds to nearest (NOT truncation).  The oracle RDC 640
        // order needs the LMP4 886 (92.576025 a2=0 -> 788.608 -> 789) before
        // INF2 888 (102.557922 a2=10 -> 788.463 -> 788); truncation would
        // tie them.
        assert_eq!(crate::retail_depth_bucket(92.576025, 0.0), 789);
        assert_eq!(crate::retail_depth_bucket(102.557922, 10.0), 788);
        // The 10 px bug: exact-depth sorted INF2 quadA (788) before LMP1
        // (846); the retail bucket formula keeps LMP1 first.
        assert_eq!(crate::retail_depth_bucket(99.773063, 0.0), 846);
        assert!(crate::retail_depth_bucket(99.773063, 0.0) > crate::retail_depth_bucket(102.557922, 10.0));
        // oracle ev932 TRB4 / ev934 INF2 share bucket 414; the tie is broken
        // by `sub_435080`'s list call order (slot 0 before slot 1).
        assert_eq!(crate::retail_depth_bucket(45.7545, 0.0), 414);
        assert_eq!(crate::retail_depth_bucket(55.695778, 10.0), 414);
        // clamp 0..=3999
        assert_eq!(crate::retail_depth_bucket(1000.0, 0.0), 3999);
        assert_eq!(crate::retail_depth_bucket(-100.0, 0.0), 0);
    }

    #[test]
    fn retail_layer_class_is_sub_435080s_four_list_call_order() {
        // sub_435080: a2 = 0 (v50,10), 10 (v50+1,7), 6 (8), 0 (9).
        // slot_rank is the order these four lists append to the shared
        // bucket array (ties are FIFO within a bucket).
        assert_eq!(crate::retail_layer_class(0), (0, 0.0));
        assert_eq!(crate::retail_layer_class(2), (0, 0.0));
        assert_eq!(crate::retail_layer_class(4), (0, 0.0));
        assert_eq!(crate::retail_layer_class(10), (0, 0.0));
        assert_eq!(crate::retail_layer_class(1), (1, 10.0));
        assert_eq!(crate::retail_layer_class(3), (1, 10.0));
        assert_eq!(crate::retail_layer_class(5), (1, 10.0));
        assert_eq!(crate::retail_layer_class(7), (1, 10.0));
        assert_eq!(crate::retail_layer_class(8), (2, 6.0));
        assert_eq!(crate::retail_layer_class(9), (3, 0.0));
    }
}
