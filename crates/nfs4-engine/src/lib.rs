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
mod engine_assets;
mod engine_helpers;
mod engine_journal;
mod engine_types;
pub mod fog;
pub mod frontend;
mod frontend_draw;
mod gold_state_runtime;
pub mod input;
pub mod lighting;
pub mod projection;
pub mod render_state;
pub mod retail_car_tint;
pub mod retail_counter;
pub mod retail_getters;
mod retail_hud_formula_data;
mod retail_hud_main_data;
mod retail_hud_mirror_data;
mod retail_hud_mirror_r725_data;
mod retail_lens_flare_main_data;
pub mod retail_markings;
pub mod retail_math;
pub mod retail_misc;
mod retail_owncar_r725_data;
mod retail_rival_206_uv_data;
mod retail_rival_r725_data;
pub mod retail_road;
pub mod retail_runtime_layers;
pub mod retail_runtime_slots_data;
pub mod retail_table;
pub mod retail_variant;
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

pub(crate) use engine_assets::*;
pub use engine_helpers::{engine_slot_mix, impact_gain, skid_gain};
pub use engine_journal::hud_scales;
pub(crate) use engine_journal::*;
pub use engine_types::MenuKey;
pub(crate) use engine_types::*;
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
    debug_captured_proj: Option<Vec<([f64; 3], [[f64; 3]; 3], [f64; 3])>>,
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
    /// Playable demo front end (title -> menu -> race); `None` outside `--demo`.
    frontend: Option<frontend::Frontend>,
    frontend_data: Option<GameData>,
    frontend_art: frontend_draw::FrontendArt,
    /// Metres/second added to the rivals' rubber-band target (demo difficulty).
    rival_difficulty_bonus: f32,
    /// Track directory currently decoded for the demo (Race Again reuses it
    /// without a second multi-second decode; a new location reloads).
    frontend_loaded_track: Option<String>,
}

mod engine_cars;
mod engine_debug;
mod engine_env;
mod engine_gameplay;
mod engine_hud;
mod engine_init;
mod engine_menu;
mod engine_params;
mod engine_render;
mod engine_replay;
mod engine_scene;
mod engine_shadow;
mod engine_state;
mod engine_track;

pub(crate) use engine_helpers::*;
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
    fn quad_list_indices_stay_inside_the_uploaded_vertices() {
        for quads in 0u32..=6 {
            let indices = quad_list_indices(quads);
            assert_eq!(indices.len() as u32, quads * 6);
            let vertices = quads * 4;
            assert!(
                indices.iter().all(|&i| i < vertices),
                "quad index outside the uploaded vertices for {quads} quads"
            );
        }
        assert_eq!(quad_list_indices(1), [0, 1, 2, 0, 2, 3]);
        assert_eq!(quad_list_indices(4).len(), 24);
        assert_eq!(*quad_list_indices(4).iter().max().unwrap(), 15);
    }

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
            if f & 1 != 0 {
                depth_on += 1;
            }
            if f & 2 != 0 {
                zwrite += 1;
            }
            if f & 4 != 0 {
                fog_on += 1;
            }
            if f & 8 != 0 {
                preset += 1;
            }
            if f & 16 != 0 {
                repeat_addr += 1;
            }
            if r[6] == 765 {
                d765 += 1;
            }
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
            format!(
                "gitdir: {}
",
                wt_gitdir.display()
            ),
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
            .flat_map(|&w| {
                (0..6).map(move |_| crate::Rvx::new(0.0, 0.0, 0.0, 1.0 / w, 0, 0.0, 0.0))
            })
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
        assert!(
            crate::retail_depth_bucket(99.773063, 0.0)
                > crate::retail_depth_bucket(102.557922, 10.0)
        );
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
