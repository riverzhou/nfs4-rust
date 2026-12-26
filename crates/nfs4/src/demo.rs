//! The `--demo` playable flow: title card -> main menu -> race type -> single
//! race setup -> car showcase -> track slide -> loading -> grid countdown ->
//! race -> results. The front-end state machine lives in `nfs4-engine`; this
//! module is the SDL3 event loop, input routing, loading card presentation and
//! the frame-scheduled input used by the scripted walkthrough.

use std::collections::HashSet;
use std::time::Instant;

use anyhow::{Context, Result};
use sdl3::event::Event;
use sdl3::keyboard::Keycode;
use sdl3::video::Window;

use nfs4_engine::config::Config;
use nfs4_engine::frontend::{FrontendEvent, FrontendKey, FrontendScreen, RaceRequest};
use nfs4_engine::timing::FramePacer;
use nfs4_engine::{Engine, Input};
use nfs4_vfs::GameData;

pub struct DemoRun<'a> {
    pub sdl: &'a sdl3::Sdl,
    pub window: &'a mut Window,
    pub engine: &'a mut Engine,
    pub data: &'a GameData,
    pub cfg: &'a Config,
    pub frame_limit: Option<u64>,
    pub screenshot: Option<&'a str>,
    pub state_json: Option<&'a str>,
    pub save_dir: &'a str,
    /// Frame-scheduled input, e.g. `"10:enter,20:down,120:+w"`.
    pub script: &'a str,
}

/// One scheduled input action.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoAction {
    /// A complete key press (front-end navigation when a menu is open, or a
    /// driving key when the race is running).
    Press(Keycode),
    /// Hold (`true`) or release (`false`) a driving key from this frame on.
    Hold(Keycode, bool),
    /// Diagnostic: end a running race at this frame (as if the laps were
    /// completed) so the results screen and its follow-up actions can be
    /// exercised by a scripted walkthrough. Never fires without a script.
    Finish,
}

#[derive(Debug, Default, Clone)]
pub struct DemoScript {
    items: Vec<(u64, DemoAction)>,
    next: usize,
}

impl DemoScript {
    pub fn parse(spec: &str) -> Result<Self> {
        let mut items = Vec::new();
        for part in spec.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            let (frame, action) = part
                .split_once(':')
                .with_context(|| format!("demo script step `{part}` (expected frame:action)"))?;
            let frame: u64 = frame
                .trim()
                .parse()
                .with_context(|| format!("demo script frame `{frame}`"))?;
            let action = action.trim();
            let parsed = if let Some(name) = action.strip_prefix('+') {
                DemoAction::Hold(
                    key_code(name).with_context(|| format!("script key `{name}`"))?,
                    true,
                )
            } else if let Some(name) = action.strip_prefix('-') {
                DemoAction::Hold(
                    key_code(name).with_context(|| format!("script key `{name}`"))?,
                    false,
                )
            } else if action.eq_ignore_ascii_case("finish") {
                DemoAction::Finish
            } else {
                DemoAction::Press(
                    key_code(action).with_context(|| format!("script action `{action}`"))?,
                )
            };
            items.push((frame, parsed));
        }
        items.sort_by_key(|(frame, _)| *frame);
        Ok(Self { items, next: 0 })
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// All actions due at or before `frame` (each action fires once).
    pub fn due(&mut self, frame: u64) -> Vec<DemoAction> {
        let mut out = Vec::new();
        while let Some((at, action)) = self.items.get(self.next) {
            if *at > frame {
                break;
            }
            out.push(action.clone());
            self.next += 1;
        }
        out
    }
}

fn key_code(name: &str) -> Option<Keycode> {
    let lower = name.trim().to_ascii_lowercase();
    Some(match lower.as_str() {
        "up" => Keycode::Up,
        "down" => Keycode::Down,
        "left" => Keycode::Left,
        "right" => Keycode::Right,
        "enter" | "return" => Keycode::Return,
        "esc" | "escape" => Keycode::Escape,
        "space" => Keycode::Space,
        "backspace" => Keycode::Backspace,
        "f11" => Keycode::F11,
        "tab" => Keycode::Tab,
        "w" => Keycode::W,
        "a" => Keycode::A,
        "s" => Keycode::S,
        "d" => Keycode::D,
        "q" => Keycode::Q,
        "e" => Keycode::E,
        "shift" | "lshift" => Keycode::LShift,
        "rshift" => Keycode::RShift,
        _ => return None,
    })
}

/// Map a key to the front-end action for the current screen.
/// `None` means "not a front-end key on this screen" (e.g. W in a race).
fn frontend_key_for(screen: FrontendScreen, key: Keycode) -> Option<FrontendKey> {
    if screen == FrontendScreen::Title {
        // "Press any key to continue" after the title fade.
        return Some(FrontendKey::Confirm);
    }
    match (screen, key) {
        (FrontendScreen::Racing, Keycode::Escape) => Some(FrontendKey::Cancel),
        (FrontendScreen::Racing, _) => None,
        (FrontendScreen::Loading, _) => None,
        (_, Keycode::Up) => Some(FrontendKey::Up),
        (_, Keycode::Down) => Some(FrontendKey::Down),
        (_, Keycode::Left) => Some(FrontendKey::Left),
        (_, Keycode::Right) => Some(FrontendKey::Right),
        (_, Keycode::Return | Keycode::KpEnter | Keycode::Space) => Some(FrontendKey::Confirm),
        (_, Keycode::Escape | Keycode::Backspace) => Some(FrontendKey::Cancel),
        _ => None,
    }
}

fn apply_event(event: FrontendEvent, pending: &mut Option<RaceRequest>, quit: &mut bool) {
    match event {
        FrontendEvent::None => {}
        FrontendEvent::Quit => *quit = true,
        FrontendEvent::RaceRequested(request) => *pending = Some(request),
    }
}

/// Route one press to the demo front end (no key-state insertion; the caller
/// owns the held-key set so synthetic presses do not stick).
fn press_frontend_key(
    engine: &mut Engine,
    key: Keycode,
    pending: &mut Option<RaceRequest>,
    quit: &mut bool,
) {
    let Some(screen) = engine.frontend_screen() else {
        return;
    };
    let Some(frontend_key) = frontend_key_for(screen, key) else {
        return;
    };
    let event = engine.frontend_key(frontend_key);
    apply_event(event, pending, quit);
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

/// Drive the whole `--demo` flow until the window is closed, a Quit menu row
/// is confirmed, or the frame limit is reached.
pub fn run_demo(run: DemoRun<'_>) -> Result<()> {
    let DemoRun {
        sdl,
        window,
        engine,
        data,
        cfg,
        frame_limit,
        screenshot,
        state_json,
        save_dir,
        script,
    } = run;
    let mut script = DemoScript::parse(script)?;
    if script.is_empty() {
        log::info!("demo: no --demo-script; waiting for keyboard input");
    }
    // The demo is keyboard driven; keep the system cursor visible for the
    // menus (there is no mouse-look in the driving model to capture for).
    let mut pump = sdl
        .event_pump()
        .map_err(|e| anyhow::anyhow!("SDL event pump: {e}"))?;
    engine.begin_frontend(data, &cfg.render.menu_language)?;

    let mut keys: HashSet<Keycode> = HashSet::new();
    let mut input = Input::default();
    let mut pacer = FramePacer::new(cfg.sync.mode, cfg.sync.fixed_hz);
    // Automated runs (frame limit / screenshot) advance the demo on a fixed
    // 1/60 s step per presented frame: frame-scheduled scripts, the title fade
    // and the 8 s countdown then behave identically on any machine speed. A
    // manual run keeps the configured sync mode (audio master / fixed / off).
    let fixed_step = (frame_limit.is_some() || screenshot.is_some()).then_some(1.0 / 60.0f32);
    let mut last = Instant::now();
    let mut pending_race: Option<RaceRequest> = None;
    let mut quit = false;
    let mut load_error: Option<anyhow::Error> = None;
    let mut capture_requested = false;
    let mut last_screen = engine.frontend_screen();

    'run: loop {
        if let Some(limit) = frame_limit {
            if engine.frames_presented >= limit {
                break 'run;
            }
        }
        for event in pump.poll_iter() {
            match event {
                Event::Quit { .. } => break 'run,
                Event::KeyDown {
                    keycode: Some(key),
                    repeat,
                    ..
                } => {
                    if key == Keycode::F11 && !repeat {
                        let fullscreen =
                            window.fullscreen_state() == sdl3::video::FullscreenType::Off;
                        window.set_fullscreen(fullscreen)?;
                    }
                    if !repeat {
                        press_frontend_key(engine, key, &mut pending_race, &mut quit);
                        keys.insert(key);
                    }
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    keys.remove(&key);
                }
                _ => {}
            }
        }

        // Frame-scheduled input for scripted walkthroughs / regression runs.
        for action in script.due(engine.frames_presented) {
            match action {
                DemoAction::Press(key) => {
                    press_frontend_key(engine, key, &mut pending_race, &mut quit);
                }
                DemoAction::Hold(key, true) => {
                    keys.insert(key);
                }
                DemoAction::Hold(key, false) => {
                    keys.remove(&key);
                }
                DemoAction::Finish => {
                    if engine.frontend_screen() == Some(FrontendScreen::Racing)
                        && !engine.race.finished
                    {
                        diagnostic_finish(&mut engine.race);
                        log::info!("demo: script `finish` ends the race (diagnostic)");
                    }
                }
            }
        }
        if quit {
            break 'run;
        }

        // A menu action asked for the grid. The Loading card must reach the
        // screen before the blocking track decode, so present it now (the
        // state machine is already in `Loading`).
        if let Some(request) = pending_race.take() {
            // If the frame budget ends exactly on this card, request the
            // capture before presenting it: the limit check below would
            // otherwise break before the normal screenshot check is reached.
            if let Some(path) = screenshot {
                if !capture_requested
                    && frame_limit.is_some_and(|limit| engine.frames_presented + 1 >= limit)
                {
                    engine.request_capture(path);
                    capture_requested = true;
                }
            }
            engine.render()?;
            let started = Instant::now();
            match engine.start_frontend_race(data, &request) {
                Ok(()) => log::info!(
                    "demo: grid loaded in {:.1}s ({} / {} / {} laps, {} live textures)",
                    started.elapsed().as_secs_f32(),
                    request.car,
                    request.track,
                    request.laps,
                    engine.thrash.live_texture_slots()
                ),
                Err(e) => {
                    log::error!("demo: race load failed: {e:#}");
                    load_error = Some(e);
                    break 'run;
                }
            }
            // A new grid starts with a clean driving state: held throttle /
            // steering from the previous race must not leak across "Race Again".
            keys.retain(|k| !is_driving_key(*k));
            last_screen = engine.frontend_screen();
            // The blocking load is not simulation time: restart the pacing
            // clock so the countdown begins at its full 8 s.
            pacer = FramePacer::new(cfg.sync.mode, cfg.sync.fixed_hz);
            last = Instant::now();
        }

        if let Some(limit) = frame_limit {
            if engine.frames_presented >= limit {
                break 'run;
            }
        }

        let now = Instant::now();
        let raw_dt = (now - last).as_secs_f32();
        let dt = match fixed_step {
            Some(step) => step,
            None => pacer.next_dt(raw_dt),
        };
        last = now;

        input.forward = axis(&keys, Keycode::W, Keycode::S);
        input.strafe = axis(&keys, Keycode::D, Keycode::A);
        input.up = axis(&keys, Keycode::Space, Keycode::LShift);
        input.boost = keys.contains(&Keycode::LShift) || keys.contains(&Keycode::RShift);
        engine.update(dt, &input);
        input.yaw = 0.0;
        input.pitch = 0.0;

        // Leaving the race (pause / results) releases any held driving keys so
        // the next race does not start with a ghost throttle.
        let screen_now = engine.frontend_screen();
        if last_screen == Some(FrontendScreen::Racing) && screen_now != Some(FrontendScreen::Racing)
        {
            keys.retain(|k| !is_driving_key(*k));
        }
        last_screen = screen_now;

        if engine.quit_requested() {
            break 'run;
        }

        let (pw, ph) = window.size_in_pixels();
        engine.thrash.request_resize(pw, ph);
        if let Some(path) = screenshot {
            // Request the capture exactly once (the loading card adds an extra
            // presented frame, so `== 30` could be skipped without --frames).
            if !capture_requested {
                let due = match frame_limit {
                    Some(limit) => engine.frames_presented + 1 >= limit,
                    None => engine.frames_presented >= 30,
                };
                if due {
                    engine.request_capture(path);
                    capture_requested = true;
                }
            }
        }
        engine.render()?;
    }

    if let Some(path) = state_json {
        let view = engine.hud_race_view();
        if let Some(parent) = std::path::Path::new(path).parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .with_context(|| format!("creating {}", parent.display()))?;
            }
        }
        let mut text = serde_json::to_string_pretty(&view)?;
        text.push('\n');
        std::fs::write(path, text).with_context(|| format!("writing demo state to {path}"))?;
        log::info!(
            "demo state: lap {}/{} position {}/{} time {:.2}s speed {:.1} km/h -> {}",
            view.lap,
            view.laps,
            view.position,
            view.racers,
            view.time_s,
            view.speed_kmh,
            path
        );
    }
    if let Some(bytes) = engine.config_dat_bytes() {
        if std::fs::create_dir_all(save_dir).is_ok() {
            let path = std::path::Path::new(save_dir).join("config.dat");
            match std::fs::write(&path, &bytes) {
                Ok(()) => log::info!("config.dat saved to {}", path.display()),
                Err(e) => log::warn!("config.dat save failed: {e}"),
            }
        }
    }
    if let Some(err) = load_error {
        return Err(err);
    }
    Ok(())
}

/// Keys that drive the car; they are cleared on leaving / restarting a race.
fn is_driving_key(key: Keycode) -> bool {
    matches!(
        key,
        Keycode::W
            | Keycode::A
            | Keycode::S
            | Keycode::D
            | Keycode::LShift
            | Keycode::RShift
            | Keycode::Space
    )
}

/// Diagnostic `finish` script step: record the elapsed race time as lap
/// splits and flag the race finished. The current lap index is deliberately
/// not advanced: `RaceSummary::from_race` classifies the player by
/// `(lap-1)*circuit+s`, so keeping `lap` at the live lap keeps the live
/// classification (a diagnostic finish must not promote the player to 1st).
fn diagnostic_finish(race: &mut nfs4_engine::RaceState) {
    if race.finished {
        return;
    }
    let laps = race.laps.max(1);
    let per_lap = ((race.time.max(1.0) * 64.0) as u32 / laps).max(1);
    race.lap_times_ticks = vec![per_lap; laps as usize];
    race.best = Some(per_lap as f32 / 64.0);
    race.finished = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn script_parses_presses_and_holds() {
        let mut s = DemoScript::parse("10:enter, 20:down,30:esc, 40:+w, 60:-w").unwrap();
        assert!(!s.is_empty());
        assert_eq!(s.due(9), vec![]);
        assert_eq!(s.due(10), vec![DemoAction::Press(Keycode::Return)]);
        assert_eq!(
            s.due(39),
            vec![
                DemoAction::Press(Keycode::Down),
                DemoAction::Press(Keycode::Escape)
            ]
        );
        assert_eq!(s.due(40), vec![DemoAction::Hold(Keycode::W, true)]);
        assert_eq!(s.due(100), vec![DemoAction::Hold(Keycode::W, false)]);
        assert_eq!(s.due(1000), vec![]);
    }

    #[test]
    fn script_accepts_the_diagnostic_finish_step() {
        let mut s = DemoScript::parse("900:finish").unwrap();
        assert_eq!(s.due(900), vec![DemoAction::Finish]);
    }

    #[test]
    fn script_sorts_out_of_order_steps_by_frame() {
        let mut s = DemoScript::parse("30:enter,10:down,20:up").unwrap();
        assert_eq!(s.due(15), vec![DemoAction::Press(Keycode::Down)]);
        assert_eq!(s.due(25), vec![DemoAction::Press(Keycode::Up)]);
        assert_eq!(s.due(35), vec![DemoAction::Press(Keycode::Return)]);
    }

    #[test]
    fn script_rejects_bad_steps() {
        assert!(DemoScript::parse("enter").is_err());
        assert!(DemoScript::parse("10:nonsense").is_err());
        assert!(DemoScript::parse("x:enter").is_err());
        assert!(DemoScript::parse("10:+").is_err());
        // An empty script is valid (the demo then waits for real input).
        assert!(DemoScript::parse("  ").unwrap().is_empty());
    }

    #[test]
    fn menu_keys_and_race_driving_keys_are_separated() {
        assert_eq!(
            frontend_key_for(FrontendScreen::Main, Keycode::Return),
            Some(FrontendKey::Confirm)
        );
        assert_eq!(
            frontend_key_for(FrontendScreen::Main, Keycode::W),
            None,
            "W must not confirm a menu row"
        );
        assert_eq!(
            frontend_key_for(FrontendScreen::Racing, Keycode::W),
            None,
            "W is throttle, not a front-end key"
        );
        assert_eq!(
            frontend_key_for(FrontendScreen::Racing, Keycode::Escape),
            Some(FrontendKey::Cancel)
        );
        assert_eq!(
            frontend_key_for(FrontendScreen::Title, Keycode::W),
            Some(FrontendKey::Confirm),
            "title accepts any key"
        );
        assert_eq!(
            frontend_key_for(FrontendScreen::Loading, Keycode::Return),
            None,
            "no skipping while the grid is loading"
        );
    }
}

#[cfg(test)]
mod diagnostic_tests {
    use super::*;
    use nfs4_engine::frontend::RaceSummary;
    use nfs4_engine::RaceState;

    #[test]
    fn diagnostic_finish_keeps_the_live_classification() {
        let mut race = RaceState {
            laps: 2,
            lap: 1,
            time: 4.32,
            ..RaceState::default()
        };
        diagnostic_finish(&mut race);
        assert!(race.finished);
        assert_eq!(race.lap, 1, "the live lap index must not be advanced");
        assert_eq!(race.lap_times_ticks.len(), 2);
        assert_eq!(race.best, Some(race.lap_times_ticks[0] as f32 / 64.0));
        // Two rivals ahead of the player's live progress (s=10) stay ahead:
        // the diagnostic finish must not turn a last-place car into the winner.
        let rivals = [(0u32, 500.0f32), (0, 400.0)];
        let summary = RaceSummary::from_race(&race, &rivals, 1000.0, 10.0, "T", "C");
        assert_eq!(summary.position, 3);
        assert_eq!(summary.racers, 3);
        assert_eq!(summary.laps, 2);
        assert_eq!(summary.lap_ticks.len(), 2);
    }

    #[test]
    fn diagnostic_finish_is_idempotent() {
        let mut race = RaceState {
            laps: 1,
            lap: 1,
            time: 0.0,
            ..RaceState::default()
        };
        diagnostic_finish(&mut race);
        let ticks = race.lap_times_ticks.clone();
        diagnostic_finish(&mut race);
        assert_eq!(race.lap_times_ticks, ticks);
        assert!(race.lap_times_ticks[0] >= 1);
    }

    #[test]
    fn driving_keys_do_not_include_ui_keys() {
        assert!(is_driving_key(Keycode::W));
        assert!(is_driving_key(Keycode::Space));
        assert!(!is_driving_key(Keycode::Return));
        assert!(!is_driving_key(Keycode::Escape));
        assert!(!is_driving_key(Keycode::Down));
    }
}
