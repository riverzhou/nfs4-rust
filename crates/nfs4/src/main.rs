//! NFS4 (High Stakes) — Rust engine + Vulkan THRASH driver.
//!
//! Stage 0 of the rebuild: a native window (SDL3) with the Vulkan THRASH
//! driver rendering the engine's test scene. The same binary will grow the
//! track/car loader, menus and race simulation without changing the platform
//! or driver layers.

use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use clap::Parser;
use sdl3::event::Event;
use sdl3::keyboard::Keycode;

use nfs4_engine::camera::Camera;
use nfs4_engine::config::Config;
use nfs4_engine::{Engine, Input};

use nfs4_vfs::GameData;

mod demo;
mod rdcap;

#[derive(Parser, Debug)]
#[command(
    name = "nfs4",
    version,
    about = "Need for Speed 4: High Stakes — Rust rebuild with a Vulkan THRASH driver"
)]
struct Args {
    /// Path to the original game installation (contains DATA/).
    #[arg(long, short = 'g')]
    game: Option<String>,
    /// Track to load (DIR name under DATA/TRACKS, e.g. AQUATICA).
    #[arg(long, short = 't')]
    track: Option<String>,
    /// Car to spawn on the start line (DIR name under DATA/CARS, e.g. B911).
    #[arg(long)]
    car: Option<String>,
    /// Do not spawn a car.
    #[arg(long, default_value_t = false)]
    no_car: bool,
    /// Window width (overrides YAML).
    #[arg(long)]
    width: Option<u32>,
    /// Window height (overrides YAML).
    #[arg(long)]
    height: Option<u32>,
    /// Start fullscreen.
    #[arg(long, default_value_t = false)]
    fullscreen: bool,
    /// Disable the crosshair/simple HUD.
    #[arg(long, default_value_t = false)]
    no_hud: bool,
    /// Exit after N presented frames (used by CI and smoke tests).
    #[arg(long)]
    frames: Option<u64>,
    /// Write the last presented frame to this PNG path.
    #[arg(long)]
    screenshot: Option<String>,
    /// Play a `ghost.gst` replay: the camera follows the recorded car without
    /// any driving input (e.g. E:/NFS4/SAVEDATA/ghost.gst).
    #[arg(long)]
    replay: Option<String>,
    /// Drive the car with W/S/A/D and a chase camera (P2 preview).
    #[arg(long, default_value_t = false)]
    drive: bool,
    /// Show the title/menu overlay (P4 preview).
    #[arg(long, default_value_t = false)]
    menu: bool,
    /// Play the complete playable demo: title card -> main menu -> race type
    /// -> single race setup -> car showcase -> track slide -> loading -> grid
    /// countdown -> race -> results. Needs a resolvable NFS4 installation
    /// (--game <dir>, or the built-in auto-detection).
    #[arg(long, default_value_t = false)]
    demo: bool,
    /// Frame-scheduled input for --demo (frame:action, comma separated), e.g.
    /// "12:enter,24:enter,36:enter,48:enter,70:+w,400:-w". Actions: enter,
    /// esc, up, down, left, right, space, +w/-w (hold/release driving keys).
    #[arg(long)]
    demo_script: Option<String>,
    /// Debug: place the camera beside the spawned car.
    #[arg(long, default_value_t = false)]
    car_view: bool,
    /// Run the THRASH readback self-test (writerect -> readrect) and exit.
    #[arg(long, default_value_t = false)]
    selftest: bool,
    /// YAML configuration file (default: nfs4.yaml next to the executable/CWD).
    #[arg(long)]
    config: Option<String>,
    /// Write the engine's HUD-visible race numbers (lap/position/racers/time/
    /// speed) as JSON at exit. This is the engine-side oracle for
    /// `nfs4-tools --bin state_bridge`; numbers only, no game data.
    #[arg(long)]
    state_json: Option<String>,
}

/// Apply `NFS4_MENU_SIM` (e.g. "confirm,down,confirm") to the current menu.
fn simulate_menu(engine: &mut Engine) {
    let Ok(script) = std::env::var("NFS4_MENU_SIM") else {
        return;
    };
    for step in script.split(',').map(str::trim) {
        let key = match step.to_ascii_lowercase().as_str() {
            "up" => Some(nfs4_engine::MenuKey::Up),
            "down" => Some(nfs4_engine::MenuKey::Down),
            "left" => Some(nfs4_engine::MenuKey::Left),
            "right" => Some(nfs4_engine::MenuKey::Right),
            "confirm" => Some(nfs4_engine::MenuKey::Confirm),
            "cancel" => Some(nfs4_engine::MenuKey::Cancel),
            _ => None,
        };
        if let Some(k) = key {
            engine.menu_key(k);
        }
    }
}

fn main() -> Result<()> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info,nfs4_gfx=debug"),
    )
    .init();
    let args = Args::parse();
    let cfg = match &args.config {
        Some(path) => Config::load(std::path::Path::new(path))?,
        None => Config::discover()
            .map(|(path, cfg)| {
                log::info!("config: {}", path.display());
                cfg
            })
            .unwrap_or_default(),
    };
    let game = args.game.clone().or(cfg.game.clone());
    let track = args.track.clone().or(cfg.track.clone());
    let car = args
        .car
        .clone()
        .or(cfg.car.clone())
        .unwrap_or_else(|| "LDIA".into());
    let width = args.width.unwrap_or(cfg.window.width);
    let height = args.height.unwrap_or(cfg.window.height);
    let fullscreen = args.fullscreen || cfg.window.fullscreen;
    let hud = !args.no_hud && cfg.render.hud;
    let mut frame_limit = args.frames.or(cfg.debug.frames);
    if args.selftest {
        // Readback may lag a frame with triple buffering; give the self-test
        // enough frames to retry (see the retry loop below).
        frame_limit = Some(frame_limit.unwrap_or(14).max(14));
    }
    let screenshot = args.screenshot.clone().or(cfg.debug.screenshot.clone());
    let selftest = args.selftest || cfg.debug.selftest;
    if args.demo && selftest {
        anyhow::bail!("--selftest and --demo are mutually exclusive");
    }
    if args.demo_script.is_some() && !args.demo {
        anyhow::bail!("--demo-script requires --demo");
    }

    let data = resolve_game_data(game.as_deref());
    match &data {
        Some(d) => {
            log::info!(
                "game data: {} (DATA present: {})",
                d.root().display(),
                d.exists("DATA")
            );
            if let Some(track) = &track {
                log::info!(
                    "track requested: {track} (files present: {})",
                    d.exists(&format!("DATA/TRACKS/{track}/TR0.QFS"))
                );
            }
        }
        None => log::warn!(
            "no NFS4 installation found; running with generated demo content. Use --game <path>."
        ),
    }

    let sdl = sdl3::init().map_err(|e| anyhow::anyhow!("SDL_Init: {e}"))?;
    let audio_engine = if cfg.audio.enabled {
        match nfs4_audio::device::AudioEngine::start(&sdl, cfg.audio.sample_rate) {
            Ok(engine) => {
                if cfg.audio.demo_tone {
                    let clip = nfs4_audio::device::sine_clip(220.0, 1.0, cfg.audio.sample_rate)?;
                    engine.add_clip("tone", Arc::new(clip));
                    engine.push(nfs4_audio::AudioEvent {
                        at_frame: 0,
                        command: nfs4_audio::AudioCommand::Play {
                            name: "tone".into(),
                            gain: 0.5,
                            pan: 0.0,
                            looping: true,
                        },
                    });
                }
                log::info!("audio engine ready ({} Hz)", engine.rate);

                Some(engine)
            }
            Err(err) => {
                log::warn!("audio disabled: {err}");
                None
            }
        }
    } else {
        None
    };
    let video = sdl
        .video()
        .map_err(|e| anyhow::anyhow!("SDL_VideoInit: {e}"))?;
    video
        .vulkan_load_library_default()
        .map_err(|e| anyhow::anyhow!("SDL_Vulkan_LoadLibrary: {e}"))?;

    // Automated runs create the window hidden from the start: creating it visible
    // flashes it on the desktop (and can steal focus) before `hide()` lands.
    let automated_window = args.frames.is_some() || args.screenshot.is_some();
    let mut builder = video.window("NFS4 Vulkan THRASH", width, height);
    builder.vulkan().resizable();
    if automated_window {
        builder.hidden();
    }
    let mut window = builder.build().context("create SDL3 Vulkan window")?;
    if fullscreen {
        window.set_fullscreen(true)?;
    }
    if automated_window {
        window.hide();
    }

    let (pw, ph) = window.size_in_pixels();
    // Round463 debug-only: before spawn, decode v4 captured rival model IDs from overlay raw_ad4+0x1dc.
    if let Ok(path) = std::env::var("NFS4_CAPTURED_STATE_OVERLAY") {
        if let Some(v) = std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        {
            if let Some(rs) = v["tick451_racers"].as_array() {
                let mut names = Vec::new();
                let mut phsv = Vec::new();
                let mut grid_slots = Vec::new();
                for r in rs.iter().skip(1) {
                    let raw = r["raw_ad4"].as_str().unwrap_or("");
                    let hx = raw.as_bytes();
                    let mut bytes = Vec::new();
                    for k in (0..hx.len()).step_by(2) {
                        let nib = |c: u8| -> u8 {
                            match c {
                                b'0'..=b'9' => c - b'0',
                                b'a'..=b'f' => c - b'a' + 10,
                                b'A'..=b'F' => c - b'A' + 10,
                                _ => 0,
                            }
                        };
                        if k + 1 < hx.len() {
                            bytes.push((nib(hx[k]) << 4) | nib(hx[k + 1]));
                        }
                    }
                    if bytes.len() >= 480 {
                        let id = String::from_utf8_lossy(&bytes[476..480]).to_string();
                        names.push(id);
                    }
                    if bytes.len() >= 0xa2c {
                        // Round 696: racer paint HSV (sub_4EDF60 output at
                        // racer+0xA20/+0xA24/+0xA28) so the livery tint uses
                        // this run's palette entry instead of the pairfinal table.
                        phsv.push(format!(
                            "{}:{}:{}",
                            bytes[0xa20], bytes[0xa24], bytes[0xa28]
                        ));
                    }
                    if bytes.len() >= 0x1ec {
                        grid_slots.push(u32::from_le_bytes([
                            bytes[0x1e8],
                            bytes[0x1e9],
                            bytes[0x1ea],
                            bytes[0x1eb],
                        ]) as usize);
                    }
                }
                if names.len() == 7 {
                    std::env::set_var("NFS4_CAPTURED_RIVAL_MODELS", names.join(","));
                    log::warn!("DEBUG captured rival model IDs: {:?}", names);
                }
                if phsv.len() == 7 {
                    std::env::set_var("NFS4_CAPTURED_RIVAL_PAINT_HSV", phsv.join(","));
                    log::warn!("DEBUG captured rival paint HSV: {:?}", phsv);
                }
                // Round 697: the livery C12 row and mask are chosen by
                // RacerInfo+0x6C, the driver-table row id (sub_508610 ->
                // sub_40A500); the driver name comes from the same table row
                // (sub_40A4C0).  hud_opponents.name is the tick451 v4-glyph
                // decode per grid_slot, so slot -> name -> driver id gives the
                // per-rival id without a new capture.  If any name is unknown
                // the env stays unset and the engine keeps the Round 696
                // nearest-paint index for C12/mask.
                let mut slot_names: Vec<Option<String>> = vec![None; 8];
                if let Some(arr) = v["hud_opponents"].as_array() {
                    for e in arr {
                        let nm = e["name"].as_str().unwrap_or("").trim();
                        let slot = e["grid_slot"].as_u64().unwrap_or(u64::MAX) as usize;
                        if slot < 8 && !nm.is_empty() {
                            slot_names[slot] = Some(nm.to_string());
                        }
                    }
                }
                if grid_slots.len() == 7 {
                    let idxs: Vec<Option<usize>> = grid_slots
                        .iter()
                        .map(|&slot| {
                            slot_names
                                .get(slot)
                                .and_then(|n| n.as_deref())
                                .and_then(nfs4_engine::retail_car_tint::driver_index_for_name)
                        })
                        .collect();
                    if idxs.iter().all(|i| i.is_some()) {
                        let spec: Vec<String> =
                            idxs.iter().map(|i| i.unwrap().to_string()).collect();
                        let named: Vec<String> = grid_slots
                            .iter()
                            .zip(idxs.iter())
                            .map(|(&slot, i)| {
                                format!(
                                    "{}={}",
                                    slot_names
                                        .get(slot)
                                        .and_then(|n| n.as_deref())
                                        .unwrap_or("?"),
                                    i.unwrap()
                                )
                            })
                            .collect();
                        std::env::set_var("NFS4_CAPTURED_RIVAL_PALETTE_IDX", spec.join(","));
                        log::warn!("DEBUG captured rival driver name=palette idx: {:?}", named);
                    }
                    // Round 698: the number-plate atlas cells (slot 216) are
                    // in RacerInfo slot order, so this run's roster (same
                    // grid_slot -> name mapping, racer array order) reorders
                    // the embedded pairfinal atlas; unset if any name missing.
                    let roster: Vec<&str> = grid_slots
                        .iter()
                        .map(|&slot| {
                            slot_names
                                .get(slot)
                                .and_then(|n| n.as_deref())
                                .unwrap_or("")
                        })
                        .collect();
                    if roster.iter().all(|n| !n.is_empty()) {
                        std::env::set_var("NFS4_CAPTURED_RIVAL_ROSTER_NAMES", roster.join(","));
                        log::warn!(
                            "DEBUG captured rival roster names (plate atlas cells 1..7): {:?}",
                            roster
                        );
                    }
                }
            }
            // Round 727: player paint HSV (hud_opponents grid slot 0 "River") so
            // the own-car livery sheet uses the same retail tint as the rivals.
            // R725 tick451 RDC texture 1005 (bound to the own-car draws) is
            // reproduced by tint_rival_texture_hsv(..., [139,14,210]) on 99.5%
            // of texels, so this is data-derived, not a pixel-tuned tint.
            if let Some(arr) = v["hud_opponents"].as_array() {
                if let Some(e) = arr
                    .iter()
                    .find(|e| {
                        e["grid_slot"].as_u64() == Some(0) && e["name"].as_str() == Some("River")
                    })
                    .or_else(|| arr.iter().find(|e| e["name"].as_str() == Some("River")))
                {
                    if let Some(p) = e["paint_hsv"].as_array() {
                        if p.len() == 3 {
                            let spec = format!(
                                "{}:{}:{}",
                                p[0].as_u64().unwrap_or(0).min(255),
                                p[1].as_u64().unwrap_or(0).min(255),
                                p[2].as_u64().unwrap_or(0).min(255)
                            );
                            std::env::set_var("NFS4_CAPTURED_OWN_PAINT_HSV", &spec);
                            log::warn!("DEBUG captured own-car paint HSV: {spec}");
                        }
                    }
                }
            }
            // Round 688: the overlay's `rival_extra_parts` field is gone.
            // `sub_50DD60` part selection is the state predicate
            // `depth = forward·(racer.pos − camera.pos)` + `RacerInfo+0x10`
            // car_catalog_id, evaluated per frame in the engine draw
            // (`rival_extra_part_mask_from_state`).
            // Round669 legacy fallback: optional per-rival dark 206-pass
            // colour scale carried by the overlay.  Since Round685 the default
            // is the retail integer HSV formula from raw_ad4 +0x98C paint and
            // +0xA28 V (applied below); this scale is only consulted when those
            // captured fields are absent.
            if let Some(ks) = v["rival_primary_k"].as_array() {
                let vals: Vec<String> = ks
                    .iter()
                    .filter_map(|k| k.as_f64())
                    .map(|k| k.to_string())
                    .collect();
                if vals.len() == 7 {
                    std::env::set_var("NFS4_CAPTURED_PRIMARY_K", vals.join(","));
                    log::warn!("DEBUG captured rival primary k: {:?}", vals);
                }
            }
        }
    }
    let mut engine = Engine::new(&window, pw, ph)?;
    // Round 665 debug input: HUD canvas width state (retail dword_853A98 as
    // consumed by sub_4DDF90 for the slot217 marker sizes).  Default keeps
    // the 3840 journal1455 snapshot; the tick451 v4 oracle implies 2880.
    if let Ok(w) = std::env::var("NFS4_HUD_CANVAS_WIDTH") {
        if let Ok(w) = w.parse::<f32>() {
            engine.set_hud_canvas_width(w);
            log::info!("HUD canvas width state: {w}");
        }
    }
    if let Some(audio) = &audio_engine {
        engine.attach_audio(audio.state.clone());
    }
    engine.set_audio_rate(cfg.audio.sample_rate);
    engine.show_hud = hud;
    // Applied again after SAVEDATA/config.dat is loaded (below), otherwise the
    // player's saved settings would override the YAML for captures.
    engine.set_environment(cfg.render.fog, cfg.render.sky);
    engine.set_hud_layout(cfg.render.hud_layout.clone());
    engine.set_menu_language(cfg.render.menu_language.clone());
    if let Some(a) = cfg.render.cloud_alpha {
        unsafe { std::env::set_var("NFS4_CLOUD_ALPHA", format!("{a}")) };
    }
    if cfg.render.cloud_proc == Some(true) {
        unsafe { std::env::set_var("NFS4_CLOUD_PROC", "1") };
    }
    if cfg.render.markings == Some(false) {
        unsafe { std::env::set_var("NFS4_NO_MARKINGS", "1") };
    }
    if let Some(g) = &cfg.render.road_gain {
        let text = match g {
            serde_yaml::Value::Number(n) => n.to_string(),
            serde_yaml::Value::String(s) => s.clone(),
            _ => String::new(),
        };
        if !text.is_empty() {
            unsafe { std::env::set_var("NFS4_TEX_GAIN", text) };
        }
    }
    if let Some(g) = &cfg.render.rock_gain {
        let text = match g {
            serde_yaml::Value::Number(n) => n.to_string(),
            serde_yaml::Value::String(s) => s.clone(),
            _ => String::new(),
        };
        if !text.is_empty() {
            unsafe {
                std::env::set_var("NFS4_TEX_GAIN", text);
                std::env::set_var("NFS4_TEX_GAIN_PREFIXES", "CA");
            }
        }
    }
    if let Some(t) = &cfg.render.fog_tint {
        unsafe { std::env::set_var("NFS4_FOG_TINT", t) };
    }
    if let Some(v) = cfg.render.sky_top.clone() {
        unsafe { std::env::set_var("NFS4_SKY_TOP", format!("FF{v}")) };
    }
    if let Some(v) = cfg.render.sky_2.clone() {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("FF{v}")) };
    }
    if let Some(a) = cfg.render.map_bg_alpha {
        unsafe { std::env::set_var("NFS4_MAP_ALPHA", format!("{a}")) };
    }
    if let Some(bg) = &cfg.render.map_bg {
        unsafe { std::env::set_var("NFS4_MAP_BG", bg) };
    }
    if let Some(spec) = &cfg.render.trees_at {
        unsafe { std::env::set_var("NFS4_TREES_AT", spec) };
    }
    if let Some(step) = cfg.render.trees {
        unsafe { std::env::set_var("NFS4_TREES", format!("{step}")) };
    }
    if cfg.render.tickets_panel == Some(true) {
        unsafe { std::env::set_var("NFS4_TICKETS_PANEL", "1") };
    }
    if cfg.render.mirror_noflip == Some(true) {
        unsafe { std::env::set_var("NFS4_MIRROR_NOFLIP", "1") };
    }
    if let Some(f) = cfg.render.mirror_fov {
        unsafe { std::env::set_var("NFS4_MIRROR_FOV", format!("{f}")) };
    }
    if let Some(k) = cfg.render.hud_list_scale {
        unsafe { std::env::set_var("NFS4_LIST_TS", format!("{k}")) };
    }
    if let Some(g) = cfg.render.hud_gamma {
        unsafe { std::env::set_var("NFS4_HUD_GAMMA", format!("{g}")) };
    }
    if let Some(k) = cfg.render.texture_contrast {
        unsafe { std::env::set_var("NFS4_TEX_CONTRAST", format!("{k}")) };
    }
    if let Some(sh) = cfg.render.dial_sheet.as_ref() {
        unsafe { std::env::set_var("NFS4_DIAL_SHEET", sh) };
    }
    if let Some(d) = cfg.render.mirror_dist {
        unsafe { std::env::set_var("NFS4_MIRROR_DIST", format!("{d}")) };
    }
    if let Some(t) = cfg.render.hud_alpha_test {
        unsafe { std::env::set_var("NFS4_HUD_ALPHA_TEST", format!("{t}")) };
    }
    if cfg.render.sky_precompensate == Some(true) {
        unsafe { std::env::set_var("NFS4_SKY_PRECOMP", "1") };
    }
    if let Some(v) = cfg.render.panorama.as_ref() {
        unsafe { std::env::set_var("NFS4_PANORAMA", v) };
    }
    if let Some(v) = cfg.render.ambient {
        unsafe { std::env::set_var("NFS4_AMBIENT", format!("{v}")) };
    }
    if let Some(v) = cfg.render.car_scale {
        unsafe { std::env::set_var("NFS4_CAR_SCALE", format!("{v}")) };
    }
    if let Some(v) = cfg.render.sky_top_end {
        unsafe { std::env::set_var("NFS4_SKY_TOP_END", v.to_string()) };
    }
    if let Some(v) = cfg.render.sky_span {
        unsafe { std::env::set_var("NFS4_SKY_SPAN", format!("{v}")) };
    }
    if let Some(m) = &cfg.render.sky_mode {
        unsafe { std::env::set_var("NFS4_SKY_MODE", m) };
    }
    if let Some(v) = &cfg.render.env_variant {
        unsafe { std::env::set_var("NFS4_ENV_VARIANT", v) };
    }
    engine.set_cull_distance(cfg.render.cull_distance);
    engine.set_lod_distances(cfg.render.lod_near, cfg.render.lod_far);
    engine.set_menu_text_bias(cfg.render.menu_text_bias);
    engine.set_tunnel_reverb(cfg.audio.tunnel_reverb);
    engine.set_police_enabled(cfg.race.police);
    engine.set_live_mirror(cfg.render.live_mirror && !selftest);
    if let Some(wide) = cfg.render.widescreen {
        engine.set_widescreen(wide);
    }
    if let Some(lf) = cfg.render.lens_flare {
        engine.set_lens_flare(lf);
    }
    if let Some(t) = cfg.render.ambient_tint {
        unsafe { std::env::set_var("NFS4_AMB_TINT", format!("{t}")) };
    }
    // Drive mode is the sensible default for an interactive launch; automated runs
    // (screenshot/frames) and fixed cameras must stay static so the reference
    // camera positions keep matching.
    let automated_run = args.frames.is_some() || args.screenshot.is_some();
    let interactive_run = (!automated_run || std::env::var("NFS4_FORCE_INTERACTIVE").is_ok())
        && cfg.debug.static_cam.is_none();
    let want_drive = args.drive || interactive_run;
    log::info!(
        "drive mode: {} (automated={automated_run} static_cam={})",
        want_drive,
        cfg.debug.static_cam.is_some()
    );
    if cfg.debug.static_cam.is_some() || cfg.debug.skip_countdown {
        engine.skip_countdown();
    }
    if let Some(secs) = cfg.debug.countdown_s {
        engine.set_countdown_remaining(secs);
    }
    if let Some(cam) = cfg.debug.static_cam {
        engine.set_camera_pose(
            glam::Vec3::new(cam[0], cam[1], cam[2]),
            cam[3],
            cam[4],
            cam[5],
        );
    }
    if let Ok(Ok(d)) = std::env::var("NFS4_CAR_SIDE").map(|v| v.parse::<f32>()) {
        engine.car_side_view(d);
    }
    // Applied after static_cam so a scan can override a configured pose.
    if let Ok(Ok(arc)) = std::env::var("NFS4_CAM_ARC").map(|v| v.parse::<f32>()) {
        engine.camera_to_arc(arc);
    }
    engine.set_selftest_mode(selftest);
    engine.set_hide_car(cfg.debug.hide_car);
    engine.set_hide_opponents(cfg.debug.hide_opponents);
    let player_name = if cfg.debug.player_name.is_empty() {
        "RIVER".to_string()
    } else {
        cfg.debug.player_name.clone()
    };
    engine.set_player_name(&player_name);
    if cfg.debug.flip_car {
        engine.flip_car_heading();
    }
    engine.set_best_lap(cfg.debug.best_lap_s);
    engine.set_time_alpha(cfg.debug.time_alpha);
    engine.set_race_time(cfg.debug.race_time_s);
    engine.set_clock_frozen(cfg.debug.static_cam.is_some());
    if let Some(k) = cfg.render.sun_scale {
        engine.set_sun_scale(k);
    }
    if let Some(spec) = cfg.render.tex_gain_map.clone() {
        engine.set_tex_gain_map(Some(spec));
    }
    if let Some(k) = cfg.render.uv_scale {
        unsafe { std::env::set_var("NFS4_UV_SCALE", format!("{k}")) };
    }
    if let Some(k) = cfg.render.tree_scale {
        unsafe { std::env::set_var("NFS4_TREE_SCALE", format!("{k}")) };
    }
    if let Some(dx) = cfg.render.hud_time_dx {
        engine.set_hud_time_dx(dx);
    }
    if let Some(c) = cfg.render.sky_band2 {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("0x{c:08X}")) };
    }
    if let Some((top, bottom)) = cfg.render.letterbox {
        unsafe { std::env::set_var("NFS4_LETTERBOX", format!("{top},{bottom}")) };
    }
    if cfg.render.hud_43 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_43", "1") };
    }
    if cfg.render.hud_16x9 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_16X9", "1") };
    }
    if let Some((u, v)) = cfg.render.road_uv {
        // The track mesh bakes its UVs at load time, so hand the scales over
        // through the environment before the track is built.
        unsafe {
            std::env::set_var("NFS4_ROAD_U", u.to_string());
            std::env::set_var("NFS4_ROAD_V", v.to_string());
        }
    }
    engine.set_camera_mode(match cfg.debug.camera.as_str() {
        "bumper" => 1,
        "low" => 2,
        "heli" => 3,
        "far" => 4,
        _ => 0,
    });
    log::info!("camera preset: {:?}", cfg.debug.camera);
    engine.set_rival_spacing(if cfg.debug.rival_spacing > 0.0 {
        cfg.debug.rival_spacing
    } else {
        30.0
    });
    if !cfg.debug.rival_arcs.is_empty() {
        engine.set_rival_arcs(cfg.debug.rival_arcs.clone());
    }
    engine.set_menu_text_align(&cfg.render.menu_text_align);
    engine.set_max_detail(cfg.render.max_detail);
    engine.set_fog(cfg.render.fog_mode, cfg.render.fog_density);
    engine.set_fog_range(cfg.render.fog_start, cfg.render.fog_end);
    engine.set_gpu_fog(cfg.render.gpu_fog);
    engine.set_lighting(cfg.render.lighting);
    engine.set_billboards(cfg.render.billboards);
    engine.set_foliage_alpha_ref(cfg.render.foliage_alpha_ref);
    engine.set_geom_gain(cfg.render.geom_gain);
    engine.set_shading(
        cfg.render.gamma,
        cfg.render.alpha_test.map(|a| (a.func, a.reference)),
    );
    engine.demo_speed_kmh = cfg.debug.demo_speed_kmh;
    if cfg.debug.demo_speed_kmh > 0.0 {
        unsafe { std::env::set_var("NFS4_DEMO_SPEED", cfg.debug.demo_speed_kmh.to_string()) };
    }
    if cfg.debug.demo_rpm > 0.0 {
        unsafe { std::env::set_var("NFS4_DEMO_RPM", cfg.debug.demo_rpm.to_string()) };
    }
    if !cfg.debug.demo_gear.is_empty() {
        unsafe { std::env::set_var("NFS4_DEMO_GEAR", &cfg.debug.demo_gear) };
    }
    engine.autodrive = cfg.debug.autodrive;
    engine.start_s = cfg.debug.start_s;
    unsafe { std::env::set_var("NFS4_SKY_CURVE", format!("{}", cfg.render.sky_curve)) };
    if let Some(rows) = &cfg.debug.list_rows {
        unsafe { std::env::set_var("NFS4_LIST_ROWS", rows.join(";")) };
    }
    engine.set_car_dist(cfg.debug.car_dist);
    engine.set_car_dy(cfg.debug.car_dy);
    if let Some(t) = &cfg.render.car_tint {
        unsafe { std::env::set_var("NFS4_CAR_TINT", t) };
    }
    if let Some(f) = cfg.render.car_fill {
        unsafe { std::env::set_var("NFS4_CAR_FILL", f.to_string()) };
    }
    if let Some(t) = &cfg.render.car_tex_tint {
        unsafe { std::env::set_var("NFS4_CAR_TEX_TINT", t) };
    }
    engine.steer_bias = cfg.debug.steer_bias;
    engine.lateral_offset = cfg.debug.lateral_offset;
    engine.camera = Camera::default();

    if cfg.audio.enabled {
        if let (Some(data), Some(music)) = (&data, cfg.audio.music.as_ref()) {
            if let Err(e) = engine.start_music(data, music) {
                log::warn!("music {music} not started: {e:#}");
            }
        }
    }

    let save_dir = cfg
        .save_dir
        .clone()
        .unwrap_or_else(|| "cache/savedata".to_string());
    let saved_config = std::path::Path::new(&save_dir).join("config.dat");
    let config_bytes = std::fs::read(&saved_config).ok().or_else(|| {
        data.as_ref()
            .and_then(|d| d.read("SAVEDATA/config.dat").ok())
    });
    match config_bytes {
        Some(bytes) => {
            if let Err(e) = engine.set_config_dat(&bytes) {
                log::warn!("config.dat parse failed: {e:#}");
            }
        }
        None => log::info!("config.dat not loaded"),
    }
    // The saved settings carry their own fog/HUD/widescreen flags; YAML wins for
    // captures so a reference config is reproducible regardless of the player's save.
    engine.set_environment(cfg.render.fog, cfg.render.sky);
    if let Some(wide) = cfg.render.widescreen {
        engine.set_widescreen(wide);
    }
    if let Some(lf) = cfg.render.lens_flare {
        engine.set_lens_flare(lf);
    }

    if std::env::var("NFS4_PAUSE_TEST").is_ok() {
        if let Some(data) = &data {
            let _ = engine.load_menu_background_for(data, &cfg.render.menu_language, "PAUSE");
            if let Err(e) = engine.load_menu_page(data, "DATA/MENUS/PAUSE.MNU") {
                log::warn!("pause menu failed: {e:#}");
            }
            simulate_menu(&mut engine);
        }
    }

    if args.menu && !args.demo {
        if let Some(data) = &data {
            let page = std::env::var("NFS4_MENU_PAGE").unwrap_or_else(|_| "ADVGRPH".into());
            let path = format!("DATA/MENUS/{page}.MNU");
            if let Err(e) = engine.load_menu_background_for(data, &cfg.render.menu_language, &page)
            {
                log::warn!("menu background failed: {e:#}");
            }
            match engine.load_menu_page(data, &path) {
                Ok(()) => {
                    if std::env::var("NFS4_MENU_CONFIRM").is_ok() {
                        engine.menu_key(nfs4_engine::MenuKey::Confirm);
                    }
                    simulate_menu(&mut engine);
                }
                Err(e) => log::warn!("menu page failed: {e:#}"),
            }
        }
        engine.set_menu(vec![
            "HIGH STAKES".to_string(),
            "PRESS ENTER TO RACE".to_string(),
            format!("{} / {}", track.clone().unwrap_or_default(), car),
        ]);
    }

    if !args.demo {
        if let (Some(data), Some(track)) = (&data, &track) {
            match engine.load_track(data, track) {
                Ok(()) => {
                    log::info!("loaded track {track}");
                    if !args.no_car || cfg.debug.hide_car {
                        match engine.spawn_car_at_start(data, &car) {
                            Ok(()) => {
                                log::info!("spawned car {car}");
                                if args.car_view {
                                    engine.view_car_side();
                                }
                                if want_drive {
                                    engine.set_drive_mode(true);
                                }
                            }
                            Err(e) => log::warn!("car {car} not spawned: {e:#}"),
                        }
                    }
                }
                Err(e) => log::error!("track {track} failed to load: {e:#}"),
            }
        }
    }

    // Memory-derived countdown camera oracle: applies after spawn's derived
    // grid camera but keeps the countdown race running (unlike static_cam).
    if let Some(cam) = cfg.debug.countdown_camera {
        engine.set_camera_pose(
            glam::Vec3::new(cam[0], cam[1], cam[2]),
            cam[3],
            cam[4],
            cam[5],
        );
        log::info!(
            "countdown camera override pos [{:.5},{:.5},{:.5}] yaw {:.7} pitch {:.7} fov {:.5}",
            cam[0],
            cam[1],
            cam[2],
            cam[3],
            cam[4],
            cam[5]
        );
    }
    if let Some(basis) = cfg.debug.countdown_camera_basis {
        engine.set_camera_exact_basis(
            glam::Vec3::from_array(basis[0]),
            glam::Vec3::from_array(basis[1]),
            glam::Vec3::from_array(basis[2]),
        );
        log::info!(
            "countdown camera exact basis right [{:.9},{:.9},{:.9}] up [{:.9},{:.9},{:.9}] forward [{:.9},{:.9},{:.9}]",
            basis[0][0], basis[0][1], basis[0][2],
            basis[1][0], basis[1][1], basis[1][2],
            basis[2][0], basis[2][1], basis[2][2]
        );
    }
    if let Some(kind) = cfg.debug.countdown_camera_kind {
        // Round 725: retail CameraPose.kind behind countdown_camera(.basis).
        // 3..=6 = exterior chase cameras which see the own car.
        engine.set_countdown_camera_kind(kind);
        log::info!("countdown camera kind {kind}");
    }

    // Round671: HUD best-lap record state (64 Hz ticks).  Retail
    // `dword_7C4B28` is loaded from the run's RECORDS.DAT record table by
    // `sub_52C340`; run8 tick451's FFN640 row196 is "1:33.84" (6006 ticks).
    let mut overlay_hud_best_lap_ticks: Option<u32> = None;
    // Round449 debug-only v4 captured-state overlay (env activated; default untouched).
    if let Ok(path) = std::env::var("NFS4_CAPTURED_STATE_OVERLAY") {
        match std::fs::read(&path)
            .ok()
            .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        {
            Some(v) => {
                let mut poses = Vec::new();
                let mut bases = Vec::new();
                // Round 671: racer+0xA4 (9 f32 row-major) and +0xC8 (3 f32)
                // for sub_4E9A50 (slot-11 FCE shadow-box world-y rewrite).
                let mut shadow_grounds = Vec::new();
                // Round 658: racer+0x988, the :OH Y-rotation in turns
                // (sub_50DD60 -> sub_546CB0 -> sub_4F1120 a4).
                let mut oh_turns = Vec::new();
                // Round 685: racer+0x98C paint ARGB and racer+0xA28 paint HSV
                // V for sub_50D6F0's integer HSV slot-206 colour formula.
                let mut rival_206_paints = Vec::new();
                let mut rival_206_vh = Vec::new();
                // Round727: racer0+0x453 HUD gear byte (`sub_4D3CF0`'s v63
                // source: 1 -> N, 2 -> '1', 0 -> 'R').
                let mut gear_byte: Option<u8> = None;
                // Round729: racer0+0x43C HUD speedometer needle input
                // (`sub_4D3950` -> `sub_4D3A70(a2)`).
                let mut hud_speed: Option<f32> = None;
                if let Some(rs) = v["tick451_racers"].as_array() {
                    for (ri, r) in rs.iter().enumerate() {
                        if let Some(p) = r["pos"].as_array() {
                            if p.len() == 3 {
                                poses.push([
                                    p[0].as_f64().unwrap_or(0.0) as f32,
                                    p[1].as_f64().unwrap_or(0.0) as f32,
                                    p[2].as_f64().unwrap_or(0.0) as f32,
                                ]);
                            }
                        }
                        let mut basis = [[0.0f32; 3]; 3];
                        let mut ground = [0.0f32; 9];
                        let mut ground_origin = [0.0f32; 3];
                        if let Some(raw) = r["raw_ad4"].as_str() {
                            let hx = raw.as_bytes();
                            let mut bytes = Vec::with_capacity(hx.len() / 2);
                            for k in (0..hx.len()).step_by(2) {
                                let nib = |c: u8| -> u8 {
                                    match c {
                                        b'0'..=b'9' => c - b'0',
                                        b'a'..=b'f' => c - b'a' + 10,
                                        b'A'..=b'F' => c - b'A' + 10,
                                        _ => 0,
                                    }
                                };
                                if k + 1 < hx.len() {
                                    bytes.push((nib(hx[k]) << 4) | nib(hx[k + 1]));
                                }
                            }
                            for (j, off) in [0x34usize, 0x40, 0x4c].iter().enumerate() {
                                if *off + 12 <= bytes.len() {
                                    for c in 0..3 {
                                        basis[j][c] = f32::from_le_bytes(
                                            bytes[off + c * 4..off + c * 4 + 4].try_into().unwrap(),
                                        );
                                    }
                                }
                            }
                            if 0xa4 + 36 <= bytes.len() {
                                for k in 0..9 {
                                    ground[k] = f32::from_le_bytes(
                                        bytes[0xa4 + k * 4..0xa4 + k * 4 + 4].try_into().unwrap(),
                                    );
                                }
                            }
                            if 0xc8 + 12 <= bytes.len() {
                                for k in 0..3 {
                                    ground_origin[k] = f32::from_le_bytes(
                                        bytes[0xc8 + k * 4..0xc8 + k * 4 + 4].try_into().unwrap(),
                                    );
                                }
                            }
                            if 0x988 + 4 <= bytes.len() {
                                oh_turns.push(f32::from_le_bytes(
                                    bytes[0x988..0x98c].try_into().unwrap(),
                                ));
                            }
                            if 0x98c + 4 <= bytes.len() {
                                rival_206_paints.push(u32::from_le_bytes(
                                    bytes[0x98c..0x990].try_into().unwrap(),
                                ));
                            }
                            if 0xa28 + 4 <= bytes.len() {
                                rival_206_vh.push(u32::from_le_bytes(
                                    bytes[0xa28..0xa2c].try_into().unwrap(),
                                ));
                            }
                            if ri == 0 && 0x453 < bytes.len() {
                                gear_byte = Some(bytes[0x453]);
                            }
                            if ri == 0 && 0x440 <= bytes.len() {
                                hud_speed = Some(f32::from_le_bytes(
                                    bytes[0x43c..0x440].try_into().unwrap(),
                                ));
                            }
                        }
                        bases.push(basis);
                        shadow_grounds.push((ground, ground_origin));
                    }
                }
                if poses.len() == 8 && bases.len() == 8 && shadow_grounds.len() == 8 {
                    engine.apply_captured_state_overlay(&poses, &bases, &shadow_grounds);
                    if oh_turns.len() == 8 {
                        engine.set_captured_rival_oh_turns(&oh_turns);
                    }
                    if rival_206_paints.len() == 8 && rival_206_vh.len() == 8 {
                        engine.set_captured_rival_paint(&rival_206_paints, &rival_206_vh);
                    }
                    // Round663: the captured tick is part of the overlay data.
                    // A capture run snapshots several consecutive presents (e.g.
                    // R505 seq403..408 = tick451..462); all of them share the
                    // same camera pose but not the same 64 Hz clock.  Use the
                    // overlay's own `captured_tick`/`start_tick` so one JSON can
                    // drive the engine at the exact retail tick, falling back to
                    // the historical tick451/512 constants for older overlays.
                    let captured_tick = v["captured_tick"].as_u64().unwrap_or(451);
                    let start_tick = v["start_tick"].as_u64().unwrap_or(512);
                    engine.set_captured_sim_tick(captured_tick, start_tick);
                    // Round 725: optional captured CameraPose (`tick451_camera`).
                    // Old overlays reference the tick451 Bumper pose only by
                    // sha256 and keep the config camera; new capture states add
                    // `kind` (or the raw 190-byte pose hex) so a third-person
                    // CameraPose (Heli 3 / Roof 4 / High 5 / Low 6) drives the
                    // countdown frame and its kind lifts the own-car hide rule.
                    if let Some(cam) = nfs4_engine::camera::CapturedCameraPose::from_overlay_json(
                        &v["tick451_camera"],
                    )
                    .map(|c| c.with_raw_kind(v["camera_pose_raw_190"].as_str()))
                    {
                        let (yaw, pitch) = nfs4_engine::camera::yaw_pitch_from_forward(cam.forward);
                        let fov_deg = cam
                            .fov_y_deg
                            .unwrap_or_else(|| engine.camera.fov_y.to_degrees());
                        engine.set_camera_pose(cam.position, yaw, pitch, fov_deg);
                        // Round 731: the outer chase CameraPoses (kind 3..=6)
                        // rebuild their view basis every frame in `sub_43BB50`:
                        // look-at from the pose position toward the racer
                        // target, rolled by the kind's `+0x50` angle.  The
                        // `tick451_camera` snapshot's right/up/forward are the
                        // stale look-at result of the previous view build
                        // (from the adjusted view-context position).  Redo the
                        // look-at from the pose position so the world view
                        // uses the basis retail actually rendered.
                        let mut view_basis = [cam.right, cam.up, cam.forward];
                        if let Some(kind) = cam.kind {
                            if nfs4_engine::camera::camera_kind_rebuilds_view_basis(kind)
                                && poses.len() == 8
                            {
                                let target = glam::Vec3::from_array(poses[0]);
                                let roll = nfs4_engine::camera::camera_kind_roll_turns(kind);
                                if let Some(rebuilt) =
                                    nfs4_engine::camera::retail_look_at_view_basis(
                                        cam.position,
                                        target,
                                        roll,
                                    )
                                {
                                    view_basis = rebuilt;
                                }
                            }
                        }
                        engine.set_camera_exact_basis(view_basis[0], view_basis[1], view_basis[2]);
                        if let Some(kind) = cam.kind {
                            engine.set_countdown_camera_kind(kind);
                        }
                        log::warn!(
                            "captured camera: kind {:?} pos [{:.5},{:.5},{:.5}] yaw {:.7} pitch {:.7} fov {:.5} own_car_shown_during_countdown {}",
                            cam.kind,
                            cam.position.x,
                            cam.position.y,
                            cam.position.z,
                            yaw,
                            pitch,
                            fov_deg,
                            !engine.countdown_hides_own_car()
                        );
                    }
                    if let Some(w) = v["hud_canvas_width"].as_f64() {
                        engine.set_hud_canvas_width(w as f32);
                        log::info!("captured overlay hud_canvas_width: {}", w as f32);
                    }
                    // Round669: optional minimap view mode (HUD slot 0 +0x4C
                    // dword +19, sub_4DDF90's a3): 0/1 small panel, 2/3
                    // full-screen; odd modes are north-up (no node-heading
                    // rotation in sub_4DBA60/sub_4DC790).
                    if let Some(m) = v["hud_map_mode"].as_u64() {
                        engine.set_hud_map_mode(m as u32);
                        log::info!("captured overlay hud_map_mode: {}", m);
                    }
                    // Round671: optional HUD best-lap record in 64 Hz ticks
                    // (`dword_7C4B28`, loaded from the saved record table by
                    // `sub_52C340`; the HUD slot mode 2 line in `sub_4CFBE0`
                    // formats it as the BEST row when no completed lap is
                    // smaller).  Applied after the config seed below.
                    if let Some(t) = v["hud_best_lap_ticks"].as_u64() {
                        overlay_hud_best_lap_ticks = Some(t as u32);
                        log::info!("captured overlay hud_best_lap_ticks: {}", t);
                    }
                    // Round666: optional state-built HUD opponent list.  Array
                    // indexed by grid slot (+0x1E8): {name, rank (+0x2A4),
                    // paint_hsv [h,s,v] (+0xA20) or colour}.  sub_4CF010 sorts
                    // on rank; sub_4DC260/sub_4CEF70 derive the colour.
                    if let Some(arr) = v["hud_opponents"].as_array() {
                        let mut entries = Vec::new();
                        let mut raw_palette = [0u32; 8];
                        let mut raw_palette_ok = [false; 8];
                        for e in arr {
                            let name = e["name"].as_str().unwrap_or_default().to_string();
                            let slot = e["grid_slot"].as_u64().unwrap_or(0) as u32;
                            let rank = e["rank"].as_u64().unwrap_or(0) as u32;
                            let color = if let Some(c) = e["color"].as_str() {
                                u32::from_str_radix(c.trim().trim_start_matches('#'), 16)
                                    .map(|c| if c >> 24 == 0 { 0xFF00_0000 | c } else { c })
                                    .unwrap_or(0xFFFF_FFFF)
                            } else if let Some(p) = e["paint_hsv"].as_array() {
                                if p.len() == 3 {
                                    let q = |i: usize| p[i].as_u64().unwrap_or(0).min(255) as u8;
                                    let hsv = [q(0), q(1), q(2)];
                                    if (slot as usize) < 8 {
                                        raw_palette[slot as usize] =
                                            nfs4_engine::retail_car_tint::hud_opponent_raw_palette_color(hsv);
                                        raw_palette_ok[slot as usize] = true;
                                    }
                                    nfs4_engine::retail_car_tint::hud_opponent_list_color(hsv)
                                } else {
                                    0xFFFF_FFFF
                                }
                            } else {
                                0xFFFF_FFFF
                            };
                            entries.push((name, slot, rank, color));
                        }
                        if entries.len() == 8 {
                            engine.set_hud_opponent_state(&entries);
                            if raw_palette_ok.iter().all(|&b| b) {
                                engine.set_hud_slot_palette(raw_palette);
                            }
                            if let Some(g) = gear_byte {
                                engine.set_hud_gear_byte(g);
                            }
                            if let Some(sp) = hud_speed {
                                engine.set_captured_hud_speed(sp);
                            }
                            log::info!(
                                "captured overlay hud_opponents: 8 state-built rows, gear byte {:?}, hud speed {:?}",
                                gear_byte, hud_speed
                            );
                        }
                    }
                    log::warn!("NFS4_CAPTURED_STATE_OVERLAY {path}: 8 captured racer centres+bases applied, tick{captured_tick} frozen (start_tick {start_tick})");
                } else {
                    log::warn!(
                        "captured overlay {path}: expected 8 racer positions/bases, got {}/{}",
                        poses.len(),
                        bases.len()
                    );
                }
            }
            None => log::warn!("captured overlay {path}: read/json failed"),
        }
    }
    if let Some(replay) = args.replay.as_deref() {
        match std::fs::read(replay) {
            Ok(data) => match engine.load_ghost(&data) {
                Ok(()) => log::info!("replay: {replay}"),
                Err(e) => log::warn!("replay load failed: {e:#}"),
            },
            Err(e) => log::warn!("replay read failed: {e:#}"),
        }
    }

    // Static reference shots: apply the pose *after* spawning (spawn sets a
    // chase camera) and start the race immediately.
    if cfg.debug.flip_car {
        engine.flip_car_heading();
    }
    engine.set_best_lap(cfg.debug.best_lap_s);
    // Round671: a captured run's own best-lap record overrides the journal1455
    // config seed (run8: 6006 ticks = 1:33.84, not 5964 = 1:33.18).
    if let Some(ticks) = overlay_hud_best_lap_ticks {
        engine.set_best_lap(ticks as f32 / 64.0);
    }
    engine.set_race_time(cfg.debug.race_time_s);
    if let Some(k) = cfg.render.sun_scale {
        engine.set_sun_scale(k);
    }
    if let Some(spec) = cfg.render.tex_gain_map.clone() {
        engine.set_tex_gain_map(Some(spec));
    }
    if let Some(dx) = cfg.render.hud_time_dx {
        engine.set_hud_time_dx(dx);
    }
    if let Some(c) = cfg.render.sky_band2 {
        unsafe { std::env::set_var("NFS4_SKY_2", format!("0x{c:08X}")) };
    }
    if let Some((top, bottom)) = cfg.render.letterbox {
        unsafe { std::env::set_var("NFS4_LETTERBOX", format!("{top},{bottom}")) };
    }
    if cfg.render.hud_43 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_43", "1") };
    }
    if cfg.render.hud_16x9 == Some(true) {
        unsafe { std::env::set_var("NFS4_HUD_16X9", "1") };
    }
    if let Some((u, v)) = cfg.render.road_uv {
        // The track mesh bakes its UVs at load time, so hand the scales over
        // through the environment before the track is built.
        unsafe {
            std::env::set_var("NFS4_ROAD_U", u.to_string());
            std::env::set_var("NFS4_ROAD_V", v.to_string());
        }
    }
    engine.set_camera_mode(match cfg.debug.camera.as_str() {
        "bumper" => 1,
        "low" => 2,
        "heli" => 3,
        "far" => 4,
        _ => 0,
    });
    if let Some(cam) = cfg.debug.static_cam {
        engine.skip_countdown();
        engine.set_camera_pose(
            glam::Vec3::new(cam[0], cam[1], cam[2]),
            cam[3],
            cam[4],
            cam[5],
        );
    }

    if std::env::var("NFS4_FINISH_TEST").is_ok() {
        engine.race.laps = 1;
        engine.race.finished = true;
    }

    if selftest {
        engine.thrash.enable_readback(true);
        // Exercise the THRASH state register + stage masking.
        engine
            .thrash
            .set_state(nfs4_gfx::thrash::state::GUARD_BAND, 0x1234);
        engine
            .thrash
            .set_state((3 << 16) | nfs4_gfx::thrash::state::CULL, 1);
        let states_ok = engine.thrash.get_state(nfs4_gfx::thrash::state::GUARD_BAND) == 0x1234
            && engine.thrash.get_state(nfs4_gfx::thrash::state::CULL) == 1;
        if !states_ok {
            anyhow::bail!("selftest: THRASH state register mismatch");
        }
        log::info!("selftest: readback enabled, state register OK");
    }

    if args.demo {
        let data = data.as_ref().ok_or_else(|| {
            anyhow::anyhow!(
                "--demo needs a resolvable NFS4 installation (use --game <path> if auto-detection fails)"
            )
        })?;
        if args.track.is_some()
            || args.car.is_some()
            || args.no_car
            || args.drive
            || args.car_view
            || args.replay.is_some()
            || args.menu
        {
            log::warn!(
                "--demo ignores --track/--car/--no-car/--drive/--car-view/--replay/--menu; pick the car and location in the demo menus"
            );
        }
        let script = args
            .demo_script
            .clone()
            .or_else(|| std::env::var("NFS4_DEMO_SCRIPT").ok())
            .unwrap_or_default();
        demo::run_demo(demo::DemoRun {
            sdl: &sdl,
            window: &mut window,
            engine: &mut engine,
            data,
            cfg: &cfg,
            frame_limit,
            screenshot: screenshot.as_deref(),
            state_json: args.state_json.as_deref(),
            save_dir: &save_dir,
            script: &script,
        })?;
        log::info!("shutting down");
        return Ok(());
    }

    let mouse = sdl.mouse();
    // Only capture the cursor for interactive play; automated frame-limited or
    // screenshot runs must leave the desktop usable.
    let automated = args.frames.is_some() || args.screenshot.is_some();
    if args.drive && !automated {
        mouse.set_relative_mouse_mode(&window, true);
    }

    let mut pump = sdl
        .event_pump()
        .map_err(|e| anyhow::anyhow!("SDL event pump: {e}"))?;
    let mut keys: HashSet<Keycode> = HashSet::new();
    let mut input = Input::default();
    let mut last = Instant::now();
    let mut pacer = nfs4_engine::timing::FramePacer::new(cfg.sync.mode, cfg.sync.fixed_hz);
    let mut frames = 0u64;
    let av_start = Instant::now();
    let mut av_max_drift_ms = 0.0f32;
    let mut av_base: Option<(f32, f32)> = None;
    let mut log_timer = Instant::now();

    let mut audio_wall = 0.0f64;
    let mut audio_base: Option<(f64, u64)> = None;
    'run: loop {
        for event in pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'run,
                Event::KeyDown {
                    keycode: Some(key),
                    repeat,
                    ..
                } => {
                    if key == Keycode::Escape {
                        if engine.menu_active() {
                            engine.menu_key(nfs4_engine::MenuKey::Cancel);
                        } else if let Some(data) = &data {
                            let _ = engine.load_menu_background_for(
                                data,
                                &cfg.render.menu_language,
                                "PAUSE",
                            );
                            if let Err(e) = engine.load_menu_page(data, "DATA/MENUS/PAUSE.MNU") {
                                log::warn!("pause menu failed: {e:#}");
                            }
                        } else {
                            break 'run;
                        }
                    }
                    if engine.menu_active() && !repeat {
                        let menu_key = match key {
                            Keycode::Up => Some(nfs4_engine::MenuKey::Up),
                            Keycode::Down => Some(nfs4_engine::MenuKey::Down),
                            Keycode::Left => Some(nfs4_engine::MenuKey::Left),
                            Keycode::Right => Some(nfs4_engine::MenuKey::Right),
                            Keycode::Return => Some(nfs4_engine::MenuKey::Confirm),
                            _ => None,
                        };
                        if let Some(k) = menu_key {
                            engine.menu_key(k);
                        }
                    }
                    let _ = repeat;
                    if key == Keycode::F11 && !repeat {
                        let fullscreen =
                            window.fullscreen_state() == sdl3::video::FullscreenType::Off;
                        window.set_fullscreen(fullscreen)?;
                    }
                    if !repeat {
                        keys.insert(key);
                    }
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    keys.remove(&key);
                }
                Event::MouseMotion { xrel, yrel, .. } => {
                    input.yaw += xrel * 0.0025;
                    input.pitch -= yrel * 0.0025;
                }
                _ => {}
            }
        }

        let now = Instant::now();
        let raw_dt = (now - last).as_secs_f32();
        let dt = pacer.next_dt(raw_dt);
        last = now;

        input.forward = axis(&keys, Keycode::W, Keycode::S);
        input.strafe = axis(&keys, Keycode::D, Keycode::A);
        input.up = axis(&keys, Keycode::Space, Keycode::LShift);
        input.boost = keys.contains(&Keycode::LShift) || keys.contains(&Keycode::RShift);
        rdcap::maybe_trigger(engine.frames_presented);
        engine.update(dt, &input);
        audio_wall += dt as f64;
        if let Some(frames) = engine.audio_frame_clock() {
            let base = *audio_base.get_or_insert((audio_wall, frames));
            if engine.frames_presented % 120 == 0 && engine.frames_presented > 0 {
                let rate = cfg.audio.sample_rate as f64;
                let drift_ms =
                    ((audio_wall - base.0) * rate - (frames - base.1) as f64) / rate * 1000.0;
                log::info!(
                    "audio drift: {drift_ms:.1} ms (frame {})",
                    engine.frames_presented
                );
            }
        }
        if engine.quit_requested() {
            log::info!("quit requested from menu");
            break 'run;
        }
        input.yaw = 0.0;
        input.pitch = 0.0;

        if let Some(limit) = frame_limit {
            if engine.frames_presented >= limit {
                log::info!("frame limit ({limit}) reached");
                break 'run;
            }
        }

        if selftest && engine.frames_presented < 8 {
            let mut pixels = vec![0u8; 32 * 32 * 4];
            for px in pixels.as_chunks_mut::<4>().0 {
                px.copy_from_slice(&[255, 0, 255, 255]);
            }
            engine.queue_write_rect(100.0, 100.0, 32, 32, pixels);
        }

        if selftest && engine.frames_presented < 8 {
            let mut lock = engine.thrash.lock_window();
            for px in lock.pixels.as_chunks_mut::<4>().0 {
                px.copy_from_slice(&[0, 0, 0, 0]);
            }
            // A block, not a single texel: the lock buffer is drawn with the
            // game's linear sampler, and a lone texel picks up a small blend
            // from its transparent neighbours on some drivers (lavapipe gave
            // FF03B305 instead of FF00FF00).  The block's centre is exact.
            let marker = 8usize;
            let w = lock.stride / 4;
            let h = lock.pixels.len() / lock.stride;
            let mut put_marker = |x: usize, y: usize| {
                for row in y..(y + marker).min(h) {
                    for col in x..(x + marker).min(w) {
                        let off = row * lock.stride + col * 4;
                        lock.pixels[off..off + 4].copy_from_slice(&[0, 255, 0, 255]);
                    }
                }
            };
            put_marker(5, 5);
            // Lock buffers may be window-sized (letterboxed) or logical-sized;
            // write the marker at the logical origin too so both layouts pass.
            let (ox, oy) = engine.logical_offset();
            let (mx, my) = (ox as usize + 5, oy as usize + 5);
            if mx < w && my < h {
                put_marker(mx, my);
            }
            engine.unlock_window_top(lock);
        }

        let (pw, ph) = window.size_in_pixels();
        engine.thrash.request_resize(pw, ph);
        if let Some(path) = &screenshot {
            let due = match frame_limit {
                Some(limit) => engine.frames_presented + 1 >= limit,
                None => engine.frames_presented == 30,
            };
            if due {
                engine.request_capture(path);
            }
        }
        engine.render()?;
        if let Some(audio) = &audio_engine {
            let audio_s = audio.frame_clock() as f32 / audio.rate as f32;
            let video_s = av_start.elapsed().as_secs_f32();
            // Compare deltas from the first sample so device warm-up latency
            // (audio started before the loop) is not counted as drift.
            let base = *av_base.get_or_insert((video_s, audio_s));
            let drift_ms = (((video_s - base.0) - (audio_s - base.1)).abs()) * 1000.0;
            av_max_drift_ms = av_max_drift_ms.max(drift_ms);
        }

        if selftest && engine.frames_presented >= 6 {
            let (ox, oy) = engine.logical_offset();
            let magenta = engine
                .thrash
                .read_rect(ox + 110, oy + 110, 1, 1)
                .map(|p| p[0] & 0x00FF_FFFF == 0x00FF_00FF)
                .unwrap_or(false);
            // The lockwindow buffer may be logical- or window-sized, so accept the
            // marker at either origin; probe the centre of the 8x8 block.
            let probe = 5 + 4;
            let green = [(ox + probe, oy + probe), (probe, probe)]
                .iter()
                .any(|&(x, y)| {
                    engine
                        .thrash
                        .read_rect(x, y, 1, 1)
                        .map(|p| p[0] & 0x00FF_FFFF == 0x0000_FF00)
                        .unwrap_or(false)
                });
            let magenta_px = engine
                .thrash
                .read_rect(ox + 110, oy + 110, 1, 1)
                .unwrap_or_default();
            let green_px = engine
                .thrash
                .read_rect(ox + probe, oy + probe, 1, 1)
                .unwrap_or_default();
            log::info!(
                "selftest pixels: magenta {:08X} green {:08X}",
                magenta_px.first().copied().unwrap_or(0),
                green_px.first().copied().unwrap_or(0)
            );
            let ok = magenta && green;
            if ok {
                log::info!("selftest PASS: writerect/readrect + lockwindow/unlockwindow roundtrip");
                break 'run;
            }
            // Triple-buffered readback can hand back an image one frame behind,
            // so retry until frame 12 before declaring failure.
            if engine.frames_presented >= 12 {
                log::error!("selftest FAIL: readrect did not see the written rect");
                return Err(anyhow::anyhow!("selftest failed"));
            }
            log::debug!("selftest: retry on frame {}", engine.frames_presented);
        }

        frames += 1;
        if log_timer.elapsed().as_secs_f32() >= 2.0 {
            log::debug!("{} frames presented", frames);
            frames = 0;
            log_timer = Instant::now();
        }
    }

    if let Some(audio) = &audio_engine {
        log::info!(
            "audio: {} frames mixed, latency {:.1} ms, max A/V drift {:.1} ms",
            audio.frame_clock(),
            audio.latency_ms(),
            av_max_drift_ms
        );
        if av_max_drift_ms > cfg.sync.max_drift_ms {
            log::warn!(
                "A/V drift {:.1} ms exceeds sync.max_drift_ms ({:.1})",
                av_max_drift_ms,
                cfg.sync.max_drift_ms
            );
        }
    }
    if let Some(path) = &args.state_json {
        let view = engine.hud_race_view();
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
        }
        let mut text = serde_json::to_string_pretty(&view)?;
        text.push('\n');
        std::fs::write(path, text).with_context(|| format!("writing engine state to {path}"))?;
        log::info!(
            "engine state: lap {}/{} position {}/{} time {:.2}s countdown {:.2}s speed {:.1} km/h -> {}",
            view.lap,
            view.laps,
            view.position,
            view.racers,
            view.time_s,
            view.countdown_s,
            view.speed_kmh,
            path
        );
    }
    if let Some(bytes) = engine.config_dat_bytes() {
        if std::fs::create_dir_all(&save_dir).is_ok() {
            let path = std::path::Path::new(&save_dir).join("config.dat");
            match std::fs::write(&path, &bytes) {
                Ok(()) => log::info!("config.dat saved to {}", path.display()),
                Err(e) => log::warn!("config.dat save failed: {e}"),
            }
        }
    }
    log::info!("shutting down");
    Ok(())
}

fn axis(keys: &HashSet<Keycode>, positive: Keycode, negative: Keycode) -> f32 {
    let mut v = 0.0;
    if keys.contains(&positive) {
        v += 1.0;
    }
    if keys.contains(&negative) {
        v -= 1.0;
    }
    v
}

fn resolve_game_data(explicit: Option<&str>) -> Option<GameData> {
    if let Some(path) = explicit {
        return Some(GameData::new(path));
    }
    for candidate in ["E:\\NFS4", "C:\\NFS4", "D:\\NFS4", ".", ".."] {
        if let Some(d) = GameData::auto_detect(candidate) {
            return Some(d);
        }
    }
    None
}
