//! Typed "retail race view" built from an [`ExtractedState`].
//!
//! This is the P1 bridge between raw memory numbers and the rebuilt engine's
//! `HudRaceView`: it turns the generic JSON maps into named, validated fields
//! (player = camera target, ranks = permutation, basis = orthonormal) so the
//! two sides can be diffed field by field.
//!
//! It is a **verification-only** type: the game runtime never depends on a
//! dump. Nothing here reads a file; callers pass an already extracted state.

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::extract::ExtractedState;

fn scalar<'a>(state: &'a ExtractedState, name: &str) -> Result<&'a Value> {
    match state.scalars.get(name) {
        Some(v) if !v.is_null() => Ok(v),
        _ => bail!("retail state is missing scalar {name}"),
    }
}

fn as_u32(v: &Value, what: &str) -> Result<u32> {
    v.as_u64()
        .and_then(|x| u32::try_from(x).ok())
        .with_context(|| format!("{what}: expected u32, got {v}"))
}

fn as_f32(v: &Value, what: &str) -> Result<f32> {
    v.as_f64()
        .map(|x| x as f32)
        .with_context(|| format!("{what}: expected number, got {v}"))
}

fn as_vec3(v: &Value, what: &str) -> Result<[f32; 3]> {
    let a = v
        .as_array()
        .with_context(|| format!("{what}: expected f32[3]"))?;
    if a.len() != 3 {
        bail!("{what}: expected 3 components, got {}", a.len());
    }
    Ok([
        as_f32(&a[0], what)?,
        as_f32(&a[1], what)?,
        as_f32(&a[2], what)?,
    ])
}

fn field_u32(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<u32> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_u32(v, &format!("{ctx}.{name}"))
}

fn field_f32(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<f32> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_f32(v, &format!("{ctx}.{name}"))
}

fn field_vec3(obj: &Map<String, Value>, name: &str, ctx: &str) -> Result<[f32; 3]> {
    let v = obj
        .get(name)
        .with_context(|| format!("{ctx}: missing field {name}"))?;
    as_vec3(v, &format!("{ctx}.{name}"))
}

/// One decoded `Racer` object with its runtime pointer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailRacerView {
    pub pointer: u32,
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub rank: u32,
    pub state: u32,
    pub laps_completed: u32,
    pub finish_time_ticks: u32,
    pub road_node: u32,
    pub flags: u32,
    pub speed_mps: f32,
    pub grid_slot: u32,
}

/// The active `camera_slots[0]` pose object.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailCameraView {
    pub pointer: u32,
    pub kind: u32,
    pub target0: u32,
    pub position: [f32; 3],
    pub forward: [f32; 3],
    pub up: [f32; 3],
    pub right: [f32; 3],
    pub lens: f32,
}

/// Typed view of the race-relevant part of one retail memory snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RetailRaceView {
    pub sim_tick: u32,
    pub start_tick: u32,
    pub limit_tick: u32,
    pub racer_count: u32,
    pub racers: Vec<RetailRacerView>,
    /// Index into `racers` of the camera target (the player in single player).
    pub player_index: Option<usize>,
    pub camera: Option<RetailCameraView>,
    pub screen: [u32; 2],
    pub projection: [f32; 2],
    pub gamma: f32,
    pub fog_density: u32,
    pub fog_horizon: f32,
    /// `dword_7C4CEC`: total laps (sub_52B400 finish condition; HUD LAP x/y).
    pub total_laps: u32,
    /// `dword_65A9D0`: distance of one lap in road nodes (1087 on HILLS).
    pub node_count: u32,
}

impl RetailRaceView {
    /// Builds the typed view. Errors when a required field is missing or has
    /// the wrong JSON type; semantic problems are reported by [`Self::validate`].
    pub fn from_state(state: &ExtractedState) -> Result<Self> {
        let sim_tick = as_u32(scalar(state, "race.sim_tick")?, "race.sim_tick")?;
        let start_tick = as_u32(scalar(state, "race.start_tick")?, "race.start_tick")?;
        let limit_tick = as_u32(scalar(state, "race.limit_tick")?, "race.limit_tick")?;
        let racer_count = as_u32(scalar(state, "racers.count")?, "racers.count")?;

        let rows = state
            .instances
            .get("racers")
            .context("retail state has no `racers` instance")?;
        let ptrs = state
            .pointer_arrays
            .get("racer_table")
            .context("retail state has no `racer_table` pointer array")?;
        if rows.len() != ptrs.len() {
            bail!(
                "`racers` has {} rows but `racer_table` has {} pointers",
                rows.len(),
                ptrs.len()
            );
        }
        let mut racers = Vec::with_capacity(rows.len());
        for (i, row) in rows.iter().enumerate() {
            let obj = row
                .as_object()
                .with_context(|| format!("racers[{i}] is null/unreadable"))?;
            let ctx = format!("racers[{i}]");
            let pointer = ptrs
                .get(i)
                .and_then(|p| *p)
                .and_then(|p| u32::try_from(p).ok())
                .with_context(|| format!("racer_table[{i}] pointer is unreadable"))?;
            racers.push(RetailRacerView {
                pointer,
                position: field_vec3(obj, "position", &ctx)?,
                forward: field_vec3(obj, "forward", &ctx)?,
                up: field_vec3(obj, "up", &ctx)?,
                right: field_vec3(obj, "right", &ctx)?,
                rank: field_u32(obj, "rank", &ctx)?,
                state: field_u32(obj, "state", &ctx)?,
                laps_completed: field_u32(obj, "laps_completed", &ctx)?,
                finish_time_ticks: field_u32(obj, "finish_time_ticks", &ctx)?,
                road_node: field_u32(obj, "road_node", &ctx)?,
                flags: field_u32(obj, "flags", &ctx)?,
                speed_mps: field_f32(obj, "speed_mps", &ctx)?,
                grid_slot: field_u32(obj, "grid_slot", &ctx)?,
            });
        }

        // camera_slots[0] -> CameraPose object. The pointer array supplies
        // the address; instances.camera_pose holds the decoded object.
        let cam_ptr = state
            .pointer_arrays
            .get("camera_slots")
            .and_then(|v| v.first())
            .and_then(|p| *p);
        let camera = match state
            .instances
            .get("camera_pose")
            .and_then(|v| v.first())
            .and_then(Value::as_object)
        {
            Some(obj) => {
                let ctx = "camera_pose";
                let target0 = field_u32(obj, "target0", ctx)?;
                let camera = RetailCameraView {
                    pointer: cam_ptr.and_then(|p| u32::try_from(p).ok()).unwrap_or(0),
                    kind: field_u32(obj, "kind", ctx)?,
                    target0,
                    position: field_vec3(obj, "position", ctx)?,
                    forward: field_vec3(obj, "forward", ctx)?,
                    up: field_vec3(obj, "up", ctx)?,
                    right: field_vec3(obj, "right", ctx)?,
                    lens: field_f32(obj, "lens", ctx)?,
                };
                Some(camera)
            }
            None => None,
        };

        // Player = the racer pointed to by the primary camera target.
        let player_index = camera
            .as_ref()
            .and_then(|c| ptrs.iter().position(|p| *p == Some(c.target0 as u64)));

        Ok(Self {
            sim_tick,
            start_tick,
            limit_tick,
            racer_count,
            racers,
            player_index,
            camera,
            screen: [
                as_u32(
                    scalar(state, "display.screen_width")?,
                    "display.screen_width",
                )?,
                as_u32(
                    scalar(state, "display.screen_height")?,
                    "display.screen_height",
                )?,
            ],
            projection: [
                as_f32(scalar(state, "projection.h")?, "projection.h")?,
                as_f32(scalar(state, "projection.v")?, "projection.v")?,
            ],
            gamma: as_f32(scalar(state, "render.gamma")?, "render.gamma")?,
            fog_density: as_u32(scalar(state, "fog.density")?, "fog.density")?,
            fog_horizon: as_f32(scalar(state, "fog.horizon")?, "fog.horizon")?,
            total_laps: as_u32(scalar(state, "race.total_laps")?, "race.total_laps")?,
            node_count: as_u32(scalar(state, "track.node_count")?, "track.node_count")?,
        })
    }

    pub fn player(&self) -> Option<&RetailRacerView> {
        self.player_index.and_then(|i| self.racers.get(i))
    }

    /// Race clock elapsed since the start tick, in 1/64 s ticks.
    pub fn race_elapsed_ticks(&self) -> u32 {
        self.sim_tick.saturating_sub(self.start_tick)
    }

    /// Race clock elapsed seconds (1 tick = 1/64 s, sub_41C850 / sub_4D5100).
    /// This is **not** the HUD `TIME` value, which is a lap timer.
    pub fn race_elapsed_seconds(&self) -> f32 {
        self.race_elapsed_ticks() as f32 / 64.0
    }

    /// HUD `LAP` display: completed laps are 0-based, the HUD shows +1.
    pub fn hud_lap_display(&self) -> Option<u32> {
        self.player().map(|p| p.laps_completed.saturating_add(1))
    }

    pub fn hud_position(&self) -> Option<u32> {
        self.player().map(|p| p.rank)
    }

    pub fn hud_speed_kmh(&self) -> Option<f32> {
        self.player().map(|p| p.speed_mps * 3.6)
    }

    /// Semantic checks that must hold for a coherent snapshot. Returns a list
    /// of human-readable problems (empty = valid).
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        if self.racer_count as usize != self.racers.len() {
            problems.push(format!(
                "racers.count = {} but {} racer objects were decoded",
                self.racer_count,
                self.racers.len()
            ));
        }
        if self.screen[0] == 0 || self.screen[1] == 0 {
            problems.push("screen size has a zero dimension".into());
        }
        if self.total_laps == 0 {
            problems.push("race.total_laps is 0".into());
        }
        if self.node_count == 0 {
            problems.push("track.node_count is 0".into());
        }
        if !self.gamma.is_finite() || self.gamma <= 0.0 {
            problems.push(format!("gamma is not positive/finite: {}", self.gamma));
        }
        if self.start_tick > self.sim_tick.saturating_add(6400) {
            problems.push(format!(
                "start_tick {} is far ahead of sim_tick {}",
                self.start_tick, self.sim_tick
            ));
        }

        // Standings must be a permutation of 1..=N (finished racers rank 0
        // in sub_4CF010, so allow 0 only when state == 4).
        for (i, r) in self.racers.iter().enumerate() {
            if r.rank == 0 && r.state != 4 {
                problems.push(format!(
                    "racers[{i}].rank = 0 (finished) but state = {} != 4",
                    r.state
                ));
            }
        }
        let mut ranks: Vec<u32> = self.racers.iter().map(|r| r.rank).collect();
        ranks.sort_unstable();
        let expected: Vec<u32> = (1..=ranks.iter().filter(|&&r| r != 0).count() as u32).collect();
        let nonzero: Vec<u32> = ranks.iter().copied().filter(|&r| r != 0).collect();
        if nonzero != expected {
            problems.push(format!(
                "non-zero ranks are not a permutation of 1..=N: {ranks:?}"
            ));
        }
        for (i, r) in self.racers.iter().enumerate() {
            if r.position.iter().any(|v| !v.is_finite()) {
                problems.push(format!("racers[{i}].position is not finite"));
            }
            if !r.speed_mps.is_finite() || r.speed_mps < 0.0 {
                problems.push(format!("racers[{i}].speed_mps = {}", r.speed_mps));
            }
            for (name, v) in [("forward", r.forward), ("up", r.up), ("right", r.right)] {
                let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
                if (len - 1.0).abs() > 1e-3 {
                    problems.push(format!("racers[{i}].{name} |v| = {len} (not unit)"));
                }
            }
            let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
            if dot(r.forward, r.up).abs() > 1e-3
                || dot(r.forward, r.right).abs() > 1e-3
                || dot(r.up, r.right).abs() > 1e-3
            {
                problems.push(format!("racers[{i}] basis is not orthogonal"));
            }
            // Handedness: up x forward = right (this is what tells the real
            // forward row +0x4C from the right row +0x34; swapped names pass
            // the orthogonality check but fail this).
            let ux_f = [
                r.up[1] * r.forward[2] - r.up[2] * r.forward[1],
                r.up[2] * r.forward[0] - r.up[0] * r.forward[2],
                r.up[0] * r.forward[1] - r.up[1] * r.forward[0],
            ];
            let handed = dot(ux_f, r.right);
            if handed < 0.99 {
                problems.push(format!(
                    "racers[{i}] basis handedness: (up x forward)·right = {handed} (expected +1)"
                ));
            }
            if let Some(slot) = self.player_index {
                if i == slot && r.rank > self.racers.len() as u32 && r.rank != 0 {
                    problems.push(format!("player rank {} > racer count", r.rank));
                }
            }
        }
        if self.player_index.is_none() {
            problems.push(
                "player could not be identified (camera target is not in racer_table)".into(),
            );
        }
        if let Some(cam) = &self.camera {
            if cam.kind == 0 {
                problems.push("camera_pose.kind is 0".into());
            }
            if cam.pointer == 0 {
                problems.push("camera_slots[0] is null".into());
            }
        } else {
            problems.push("no camera_pose instance".into());
        }
        problems
    }

    /// Convenience wrapper: error unless [`Self::validate`] is clean.
    pub fn ensure_valid(&self) -> Result<()> {
        let problems = self.validate();
        if !problems.is_empty() {
            bail!(
                "retail race view failed validation: {}",
                problems.join("; ")
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn golden() -> ExtractedState {
        let text = include_str!("../../../docs/data/pairfinal_state.json");
        serde_json::from_str(text).expect("pairfinal_state.json must parse")
    }

    #[test]
    fn pairfinal_oracle_builds_a_valid_typed_view() {
        let state = golden();
        let view = RetailRaceView::from_state(&state).expect("bridge");
        let problems = view.validate();
        assert!(problems.is_empty(), "validation: {problems:?}");
        assert_eq!(view.racer_count, 8);
        assert_eq!(view.racers.len(), 8);
        assert_eq!(view.player_index, Some(0));
        assert_eq!(view.hud_lap_display(), Some(1));
        assert_eq!(view.hud_position(), Some(8));
        assert_eq!(view.race_elapsed_ticks(), 47);
        assert!((view.race_elapsed_seconds() - 0.734_375).abs() < 1e-6);
        assert_eq!(view.screen, [3840, 2160]);
        assert_eq!(view.fog_density, 30);
        assert_eq!(view.fog_horizon, 0.75);
        assert_eq!(view.total_laps, 2);
        assert_eq!(view.node_count, 1087);
        let cam = view.camera.as_ref().expect("camera");
        assert_eq!(cam.kind, 2);
        assert_eq!(cam.target0, view.racers[0].pointer);
        assert_eq!(cam.position, [-79.74755, 8.628525, 64.19691]);
    }

    #[test]
    fn validate_catches_a_broken_rank_permutation() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        view.racers[0].rank = 7; // duplicate 7, no 8
        let problems = view.validate();
        assert!(problems.iter().any(|p| p.contains("permutation")));
        assert!(view.ensure_valid().is_err());
    }

    #[test]
    fn validate_catches_swapped_forward_right_names() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        let r = &mut view.racers[0];
        std::mem::swap(&mut r.forward, &mut r.right);
        let problems = view.validate();
        assert!(
            problems.iter().any(|p| p.contains("handedness")),
            "swapped forward/right must fail handedness: {problems:?}"
        );
    }

    #[test]
    fn validate_catches_a_non_unit_basis() {
        let state = golden();
        let mut view = RetailRaceView::from_state(&state).unwrap();
        view.racers[3].forward[0] *= 2.0;
        let problems = view.validate();
        assert!(problems.iter().any(|p| p.contains("not unit")));
    }

    #[test]
    fn missing_scalar_is_an_error_not_a_guess() {
        let mut state = golden();
        state.scalars.insert("race.sim_tick".into(), Value::Null);
        assert!(RetailRaceView::from_state(&state).is_err());
    }

    #[test]
    fn pairfinal_agent_blocks_match_racers_and_grid_invariants() {
        let state = golden();
        let agents = state.instance_objects("racer_agents");
        assert_eq!(agents.len(), 8);
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let table = &state.pointer_arrays["racer_table"];
        for (i, agent) in agents.iter().enumerate() {
            let owner = agent["owner_racer"].as_u64().expect("owner_racer");
            assert_eq!(Some(owner), table[i]);
            let agent_ptr = racers[i]["agent_ptr"].as_u64().expect("agent_ptr");
            assert_eq!(agent_ptr, 0x5CB588 + i as u64 * 0x68);
            assert_eq!(agent["eligible_tick"].as_u64(), Some(640));
            assert_eq!(agent["state"].as_u64(), Some(0));
            assert_eq!(agent["follower_count"].as_u64(), Some(0));
            assert_eq!(agent["selected_follower"].as_u64(), Some(0));
            assert_eq!(agent["followers"].as_array().map(Vec::len), Some(8));
        }
    }

    #[test]
    fn pairfinal_racer0_input_fields_match_the_drive_chain() {
        let state = golden();
        let r = &state.instances["racers"][0];
        assert_eq!(r["player_index"].as_i64(), Some(0));
        assert_eq!(r["throttle_request"].as_u64(), Some(0));
        assert_eq!(r["brake_request"].as_u64(), Some(0));
        assert_eq!(r["requested_gear"].as_u64(), Some(2));
        assert_eq!(r["throttle_input"].as_u64(), Some(0));
        assert_eq!(r["brake_input"].as_u64(), Some(0));
        assert_eq!(r["previous_gear"].as_u64(), Some(1));
        assert_eq!(r["current_gear"].as_u64(), Some(2));
        assert_eq!(r["requested_steering"].as_i64(), Some(0));
        assert_eq!(r["smoothed_steering"].as_i64(), Some(0));
        assert_eq!(r["steering_accumulator"].as_u64(), Some(0x0000_0100));
        assert_eq!(r["steering_magnitude"].as_f64(), Some(0.007_812_5));
        assert_eq!(r["brake_amount"].as_f64(), Some(0.0));
        assert_eq!(r["throttle_amount"].as_f64(), Some(0.0));
        assert_eq!(r["input_update_function"].as_u64(), Some(0x0051_2D00));
        assert_eq!(r["driving_update_function"].as_u64(), Some(0x0046_0A90));
    }

    #[test]
    fn pairfinal_racer_callback_table_matches_constructor_defaults() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let shared_targets = [
            ("road_zone_update_function", 0x004F_4310),
            ("progress_update_function", 0x0052_B400),
            ("physics_state_update_function", 0x0050_2370),
            ("velocity_update_function", 0x004F_64E0),
            ("position_integration_function", 0x004F_6850),
            ("orientation_update_function", 0x004F_7020),
            ("collision_update_function", 0x0045_E2B0),
            ("driver_state_update_function", 0x0044_DDD0),
        ];
        for r in &racers {
            for (name, want) in shared_targets {
                assert_eq!(r[name].as_u64(), Some(want), "{name}");
            }
        }
        // The two already-named slots keep their player/AI split from sub_4451C0.
        assert_eq!(
            racers[0]["input_update_function"].as_u64(),
            Some(0x0051_2D00)
        );
        assert_eq!(
            racers[0]["driving_update_function"].as_u64(),
            Some(0x0046_0A90)
        );
        for r in &racers[1..] {
            assert_eq!(r["input_update_function"].as_u64(), Some(0));
            assert_eq!(r["driving_update_function"].as_u64(), Some(0x0041_23A0));
        }
    }

    #[test]
    fn pairfinal_racer_velocity_and_acceleration_vectors_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        for r in &racers {
            for key in [
                "velocity",
                "angular_velocity",
                "acceleration",
                "angular_acceleration",
            ] {
                assert_eq!(r[key].as_array().unwrap().len(), 3, "{key}");
            }
        }
        let close = |v: &serde_json::Value, want: [f64; 3]| {
            let got = v.as_array().unwrap();
            for (i, w) in want.iter().enumerate() {
                assert!((got[i].as_f64().unwrap() - *w).abs() < 1e-9, "index {i}");
            }
        };
        let r = &racers[0];
        close(
            &r["velocity"],
            [
                0.126_477_032_899_856_57,
                -0.019_856_296_479_701_996,
                -0.091_533_988_714_218_14,
            ],
        );
        close(
            &r["angular_velocity"],
            [
                -1.372_191_422_988_056e-11,
                -7.312_813_549_154_029e-11,
                9.930_762_809_307_048e-12,
            ],
        );
        close(
            &r["acceleration"],
            [
                -1.704_642_897_948_360_8e-7,
                2.821_239_464_267_933e-9,
                -1.976_929_553_393_347_3e-7,
            ],
        );
        close(
            &r["angular_acceleration"],
            [
                -4.519_736_251_928_918_6e-10,
                -4.388_112_984_088_366e-9,
                3.271_003_745_641_820_6e-10,
            ],
        );
        let ai = &racers[1];
        assert!((ai["velocity"][0].as_f64().unwrap() - 5.133_200_168_609_619).abs() < 1e-9);
        assert!((ai["acceleration"][0].as_f64().unwrap() - 8.498_548_507_690_43).abs() < 1e-6);
    }

    #[test]
    fn pairfinal_racer_road_frame_fields_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        for r in &racers {
            for key in [
                "road_frame_right",
                "road_frame_normal",
                "road_frame_forward",
                "road_frame_origin",
            ] {
                assert_eq!(r[key].as_array().unwrap().len(), 3, "{key}");
            }
        }
        let close = |v: &serde_json::Value, want: [f64; 3]| {
            let got = v.as_array().unwrap();
            for (i, w) in want.iter().enumerate() {
                assert!((got[i].as_f64().unwrap() - *w).abs() < 1e-7, "index {i}");
            }
        };
        let r0 = &racers[0];
        close(
            &r0["road_frame_right"],
            [
                -0.586_234_509_944_915_8,
                3.725_290_298_461_914e-7,
                -0.810_029_268_264_770_5,
            ],
        );
        close(
            &r0["road_frame_normal"],
            [
                0.102_172_851_562_5,
                0.991_973_876_953_125,
                -0.073_944_091_796_875,
            ],
        );
        close(
            &r0["road_frame_forward"],
            [
                0.803_588_867_187_5,
                -0.126_159_667_968_75,
                -0.581_573_486_328_125,
            ],
        );
        close(
            &r0["road_frame_origin"],
            [
                -80.545_272_827_148_44,
                7.385_642_051_696_777,
                61.689_449_310_302_734,
            ],
        );
        let headings: Vec<_> = racers
            .iter()
            .map(|r| r["road_heading_q10"].as_i64().unwrap())
            .collect();
        assert_eq!(headings, [358, 359, 359, 359, 361, 362, 364, 363]);
    }

    #[test]
    fn pairfinal_racer_handling_frame_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let close = |v: &serde_json::Value, want: [f64; 3]| {
            let got = v.as_array().unwrap();
            assert_eq!(got.len(), 3);
            for (i, w) in want.iter().enumerate() {
                assert!((got[i].as_f64().unwrap() - *w).abs() < 1e-9, "index {i}");
            }
        };
        let r0 = &racers[0];
        close(
            &r0["handling_frame_right"],
            [
                -0.586_287_796_497_345,
                3.762_695_257_591_986e-7,
                -0.810_102_880_001_068_1,
            ],
        );
        close(
            &r0["handling_frame_up"],
            [
                0.102_172_851_562_5,
                0.991_973_876_953_125,
                -0.073_944_091_796_875,
            ],
        );
        close(
            &r0["handling_frame_forward"],
            [
                0.803_633_332_252_502_4,
                -0.126_128_137_111_663_82,
                -0.581_605_732_440_948_5,
            ],
        );
        for r in &racers {
            for key in [
                "handling_frame_right",
                "handling_frame_up",
                "handling_frame_forward",
            ] {
                assert_eq!(r[key].as_array().unwrap().len(), 3, "{key}");
            }
        }
    }

    #[test]
    fn pairfinal_racer_last_road_position_is_snapshot_of_position() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r0 = &racers[0];
        let snapshot = r0["last_road_position"].as_array().unwrap();
        let want = [
            -80.791_069_030_761_72,
            8.288_383_483_886_719,
            64.952_117_919_921_88,
        ];
        for (i, w) in want.iter().enumerate() {
            assert!(
                (snapshot[i].as_f64().unwrap() - *w).abs() < 1e-9,
                "index {i}"
            );
        }
        let position = r0["position"].as_array().unwrap();
        assert_eq!(position.len(), 3);
        for r in &racers {
            let snap = r["last_road_position"].as_array().unwrap();
            let pos = r["position"].as_array().unwrap();
            assert_eq!(snap.len(), 3);
            assert_eq!(pos.len(), 3);
            // pairfinal is moving: the saved road position lags the live position.
            assert!((snap[0].as_f64().unwrap() - pos[0].as_f64().unwrap()).abs() > 1e-6);
        }
    }

    #[test]
    fn pairfinal_racer_rigid_body_fields_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r0 = &racers[0];
        let close = |key: &str, want: f64| {
            assert!(
                (r0[key].as_f64().unwrap() - want).abs() < 1e-6,
                "{key}: {:?} != {want}",
                r0[key]
            );
        };
        close("mass", 1625.0);
        close("inverse_mass", 0.000_615_384_604_316_204_8);
        close("inertia_xx", 2920.115_234_375);
        close("inertia_yy", 3247.411_865_234_375);
        close("inertia_zz", 756.036_010_742_187_5);
        close("inverse_inertia_xx", 0.000_342_452_229_233_458_64);
        close("inverse_inertia_yy", 0.000_307_937_531_033_530_83);
        close("inverse_inertia_zz", 0.001_322_688_302_025_199);
        close("body_extent_x", 0.999_999_940_395_355_2);
        close("body_extent_y", 0.629_094_183_444_976_8);
        close("body_extent_z", 2.234_999_895_095_825);
        close("bounding_radius", 2.528_039_455_413_818_4);
        assert_eq!(r0["body_shape_type"].as_u64(), Some(1));
        for r in &racers {
            assert_eq!(r["body_shape_type"].as_u64(), Some(1));
            assert!(r["mass"].as_f64().unwrap() > 0.0);
            assert!(
                (r["mass"].as_f64().unwrap() * r["inverse_mass"].as_f64().unwrap() - 1.0).abs()
                    < 1e-5
            );
            let radius = r["bounding_radius"].as_f64().unwrap();
            let norm = (r["body_extent_x"].as_f64().unwrap().powi(2)
                + r["body_extent_y"].as_f64().unwrap().powi(2)
                + r["body_extent_z"].as_f64().unwrap().powi(2))
            .sqrt();
            assert!((radius - norm).abs() < 1e-5);
        }
    }

    #[test]
    fn pairfinal_racer_local_road_normal_and_orientation_state_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r0 = &racers[0];
        let normal = r0["local_road_normal"].as_array().unwrap();
        let want = [
            -3.725_290_298_461_914e-9,
            0.999_919_176_101_684_6,
            -3.819_912_672_042_847e-5,
        ];
        for (i, w) in want.iter().enumerate() {
            assert!((normal[i].as_f64().unwrap() - *w).abs() < 1e-9, "index {i}");
        }
        for r in &racers {
            assert_eq!(r["local_road_normal"].as_array().unwrap().len(), 3);
            assert!(r["orientation_renorm_timer"].is_u64());
            assert!(r["orientation_accumulator"].is_f64());
        }
        assert_eq!(r0["orientation_renorm_timer"].as_u64(), Some(0));
        assert_eq!(r0["orientation_accumulator"].as_f64(), Some(0.0));
        assert_eq!(racers[1]["orientation_renorm_timer"].as_u64(), Some(213));
        assert!(
            (racers[1]["orientation_accumulator"].as_f64().unwrap() - 0.025_890_797_376_632_69)
                .abs()
                < 1e-9
        );
        assert_eq!(racers[7]["orientation_renorm_timer"].as_u64(), Some(215));
        assert!(
            (racers[7]["orientation_accumulator"].as_f64().unwrap() - 0.019_858_742_132_782_936)
                .abs()
                < 1e-9
        );
    }

    #[test]
    fn pairfinal_racer_road_query_fields_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r0 = &racers[0];
        assert_eq!(r0["road_query_block_index"].as_i64(), Some(133));
        assert_eq!(r0["road_query_fallback_code"].as_i64(), Some(0));
        assert_eq!(r0["road_block_ptr"].as_u64(), Some(6_362_940));
        assert_eq!(r0["road_polygon_indices_ptr"].as_u64(), Some(98_210_072));
        assert_eq!(r0["road_polygon_ptr"].as_u64(), Some(98_207_877));
        let vertex_ptrs: Vec<_> = (0..4)
            .map(|i| r0[&format!("road_hit_vertex_{i}_ptr")].as_u64().unwrap())
            .collect();
        assert_eq!(
            vertex_ptrs,
            [98_204_293, 98_204_365, 98_204_461, 98_204_473]
        );
        let close3 = |key: &str, want: [f64; 3]| {
            let got = r0[key].as_array().unwrap();
            for (i, w) in want.iter().enumerate() {
                assert!((got[i].as_f64().unwrap() - *w).abs() < 1e-9, "{key}[{i}]");
            }
        };
        close3(
            "road_query_point",
            [
                -80.883_934_020_996_1,
                8.173_211_097_717_285,
                65.019_348_144_531_25,
            ],
        );
        close3(
            "road_hit_normal",
            [
                0.102_172_851_562_5,
                0.991_973_876_953_125,
                -0.073_944_091_796_875,
            ],
        );
        close3(
            "road_hit_forward",
            [
                0.803_588_867_187_5,
                -0.126_159_667_968_75,
                -0.581_573_486_328_125,
            ],
        );
        for r in &racers {
            let block = r["road_query_block_index"].as_u64().unwrap();
            let block_ptr = r["road_block_ptr"].as_u64().unwrap();
            assert_eq!(block_ptr, 0x005E_05B4 + 4 * 378 * block);
            for i in 0..4 {
                assert!(r[&format!("road_hit_vertex_{i}_ptr")].as_u64().unwrap() >= 0x0100_0000);
            }
            assert_eq!(r["road_hit_normal"].as_array().unwrap().len(), 3);
            assert_eq!(r["road_hit_forward"].as_array().unwrap().len(), 3);
        }
    }

    #[test]
    fn pairfinal_racer_wheel_contacts_and_road_flags_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r0 = &racers[0];
        let want = [
            (
                "wheel_contact_position_0",
                [
                    -78.472_938_537_597_66,
                    7.382_443_428_039_551,
                    64.508_850_097_656_25,
                ],
            ),
            (
                "wheel_contact_position_1",
                [
                    -79.645_515_441_894_53,
                    7.382_444_381_713_867,
                    62.888_641_357_421_875,
                ],
            ),
            (
                "wheel_contact_position_2",
                [
                    -82.065_177_917_480_47,
                    7.946_236_610_412_598,
                    67.108_627_319_335_94,
                ],
            ),
            (
                "wheel_contact_position_3",
                [
                    -83.237_754_821_777_34,
                    7.946_237_564_086_914,
                    65.488_418_579_101_56,
                ],
            ),
        ];
        for (key, vec) in want {
            let got = r0[key].as_array().unwrap();
            assert_eq!(got.len(), 3, "{key}");
            for (i, w) in vec.iter().enumerate() {
                assert!((got[i].as_f64().unwrap() - *w).abs() < 1e-7, "{key}[{i}]");
            }
        }
        for r in &racers {
            for i in 0..4 {
                assert_eq!(
                    r[&format!("wheel_contact_position_{i}")]
                        .as_array()
                        .unwrap()
                        .len(),
                    3
                );
            }
            assert_eq!(r["road_node_changed_flag"].as_u64(), Some(0));
            assert_eq!(r["road_polygon_changed_flag"].as_u64(), Some(0));
        }
    }

    #[test]
    fn pairfinal_racer_road_height_clearance_and_planar_speed_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        assert!((racers[0]["road_height"].as_f64().unwrap() - 7.664_313_793_182_373).abs() < 1e-9);
        assert_eq!(racers[0]["road_clearance"].as_f64(), Some(0.0));
        assert!(
            (racers[7]["road_clearance"].as_f64().unwrap() - 0.000_320_315_361_022_949_2).abs()
                < 1e-12
        );
        assert!(
            (racers[0]["planar_speed"].as_f64().unwrap() - 0.156_806_811_690_330_5).abs() < 1e-9
        );
        assert!((racers[1]["planar_speed"].as_f64().unwrap() - 5.673_623_561_859_131).abs() < 1e-7);
        for r in &racers {
            let vx = r["velocity"][0].as_f64().unwrap();
            let vz = r["velocity"][2].as_f64().unwrap();
            let want = (vx * vx + vz * vz).sqrt();
            // planar_speed was computed before the last velocity update in this snapshot.
            assert!((r["planar_speed"].as_f64().unwrap() - want).abs() <= want.max(0.01) * 0.15);
            assert!(r["planar_speed"].as_f64().unwrap() >= 0.0);
            assert!(r["road_height"].as_f64().unwrap().is_finite());
            assert!(r["road_clearance"].as_f64().unwrap() >= 0.0);
        }
    }

    #[test]
    fn pairfinal_racer_wheel_force_and_grip_scales_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        for i in 0..4 {
            let force = racers[0][&format!("wheel_force_scale_{i}")]
                .as_f64()
                .unwrap();
            let grip = racers[0][&format!("wheel_grip_scale_{i}")]
                .as_f64()
                .unwrap();
            assert!((force - 1.002_249_956_130_981_4).abs() < 1e-9);
            assert!((grip - 1.239_967_346_191_406_2).abs() < 1e-9);
        }
        for r in &racers[1..] {
            for i in 0..4 {
                assert_eq!(r[&format!("wheel_force_scale_{i}")].as_f64(), Some(0.0));
                assert_eq!(r[&format!("wheel_grip_scale_{i}")].as_f64(), Some(0.0));
            }
        }
    }

    #[test]
    fn pairfinal_racer_lateral_offset_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        assert!(
            (racers[0]["lateral_offset"].as_f64().unwrap() + 2.498_734_712_600_708).abs() < 1e-9
        );
        assert!(
            (racers[1]["lateral_offset"].as_f64().unwrap() - 2.431_479_930_877_685_5).abs() < 1e-9
        );
        for (i, r) in racers.iter().enumerate() {
            let v = r["lateral_offset"].as_f64().unwrap();
            assert_eq!(v.is_sign_negative(), i % 2 == 0, "alternating grid side");
            assert!(v.abs() > 2.0 && v.abs() < 2.7);
        }
    }

    #[test]
    fn pairfinal_racer_tire_curve_params_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            0.050_000_000_745_058_06,
            0.3125,
            0.416_666_626_930_236_8,
            8.0,
        ];
        for r in &racers {
            for (i, w) in want.iter().enumerate() {
                assert!((r[&format!("tire_curve_param_{i}")].as_f64().unwrap() - w).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn pairfinal_racer_road_surface_fields_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        for r in &racers {
            let raw = r["road_surface_raw"].as_u64().unwrap();
            let code = r["road_surface_code"].as_u64().unwrap();
            assert_eq!(raw, 1);
            assert_eq!(code, 1);
            assert_eq!(code, raw & 0x1F);
        }
    }

    #[test]
    fn pairfinal_racer_support_radius_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            0.999_818_384_647_369_4,
            1.307_115_316_390_991_2,
            1.057_872_295_379_638_7,
            1.314_597_845_077_514_6,
            1.030_492_782_592_773_4,
            1.182_198_524_475_097_7,
            1.051_629_185_676_574_7,
            1.263_030_767_440_796,
        ];
        for (r, w) in racers.iter().zip(want) {
            assert!((r["support_radius"].as_f64().unwrap() - w).abs() < 1e-9);
        }
    }

    #[test]
    fn pairfinal_racer_driving_direction_flag_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        for r in racers {
            assert_eq!(r["driving_direction_flag"].as_u64(), Some(0));
        }
    }

    #[test]
    fn pairfinal_racer_road_lane_indices_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [6, 7, 6, 7, 6, 7, 6, 7];
        for (i, r) in racers.iter().enumerate() {
            assert_eq!(r["road_lane_index"].as_i64(), Some(want[i]));
            assert_eq!(r["road_lane_index_left_extent"].as_i64(), Some(want[i]));
            assert_eq!(r["road_lane_index_right_extent"].as_i64(), Some(want[i]));
        }
    }

    #[test]
    fn pairfinal_racer_heading_q10_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        assert_eq!(racers[0]["heading_q10"].as_i64(), Some(358));
        assert_eq!(racers[1]["heading_q10"].as_i64(), Some(336));
        for r in &racers {
            let fx = r["handling_frame_forward"][0].as_f64().unwrap();
            let fz = r["handling_frame_forward"][2].as_f64().unwrap();
            let pred = (fx.atan2(fz) / (2.0 * std::f64::consts::PI) * 1024.0) as i64;
            let got = r["heading_q10"].as_i64().unwrap();
            // snapshot heading was written before the last handling-frame update in a tick
            assert!((got - pred).abs() <= 4, "got {got}, pred {pred}");
        }
    }

    #[test]
    fn pairfinal_racer_ai_power_factor_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            1.0,
            0.923_999_965_190_887_5,
            0.800_800_025_463_104_2,
            0.923_999_965_190_887_5,
            0.835_999_965_667_724_6,
            0.923_999_965_190_887_5,
            0.810_919_940_471_649_2,
            0.800_800_025_463_104_2,
        ];
        for (r, w) in racers.iter().zip(want) {
            assert!((r["ai_power_factor"].as_f64().unwrap() - w).abs() < 1e-9);
        }
    }

    #[test]
    fn pairfinal_racer_speed_target_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            0.0,
            73.427_612_304_687_5,
            62.692_161_560_058_594,
            75.665_336_608_886_72,
            59.263_111_114_501_95,
            67.309_219_360_351_56,
            66.405_334_472_656_25,
            62.692_161_560_058_594,
        ];
        for (r, w) in racers.iter().zip(want) {
            assert!((r["speed_target"].as_f64().unwrap() - w).abs() < 1e-6);
        }
    }

    #[test]
    fn pairfinal_racer_lane_speed_base_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        assert_eq!(racers[0]["lane_speed_base"].as_f64(), Some(0.0));
        for r in &racers[1..7] {
            assert_eq!(r["lane_speed_base"].as_f64(), Some(-2.0));
        }
        assert_eq!(racers[7]["lane_speed_base"].as_f64(), Some(-2.25));
    }

    #[test]
    fn pairfinal_racer_speed_extrapolation_factor_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            0.0,
            1.064_206_838_607_788,
            1.002_817_153_930_664,
            1.190_178_155_899_047_9,
            0.618_000_447_750_091_6,
            0.719_775_021_076_202_4,
            1.190_178_155_899_047_9,
            1.002_817_153_930_664,
        ];
        for (r, w) in racers.iter().zip(want) {
            assert!((r["speed_extrapolation_factor"].as_f64().unwrap() - w).abs() < 1e-9);
        }
    }

    #[test]
    fn pairfinal_racer_wheel_query_records_match_road_query_layout() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r = &racers[0];
        for i in 0..4 {
            assert_eq!(r[&format!("wheel_query_{i}_road_node")], r["road_node"]);
            assert_eq!(
                r[&format!("wheel_query_{i}_block_index")],
                r["road_query_block_index"]
            );
            assert_eq!(r[&format!("wheel_query_{i}_normal")], r["road_hit_normal"]);
            assert_eq!(
                r[&format!("wheel_query_{i}_forward")],
                r["road_hit_forward"]
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_block_ptr")],
                r["road_block_ptr"]
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_polygon_indices_ptr")],
                r["road_polygon_indices_ptr"]
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_polygon_ptr")],
                r["road_polygon_ptr"]
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_node_changed_flag")].as_u64(),
                Some(0)
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_polygon_changed_flag")].as_u64(),
                Some(1)
            );
            assert_eq!(
                r[&format!("wheel_query_{i}_fallback_code")].as_i64(),
                Some(0)
            );
        }
        let p0 = r["wheel_query_0_point"].as_array().unwrap();
        assert!((p0[0].as_f64().unwrap() + 79.604_827_880_859_38).abs() < 1e-9);
        assert!((p0[1].as_f64().unwrap() - 7.537_024_974_822_998).abs() < 1e-9);
        assert!((p0[2].as_f64().unwrap() - 65.019_332_885_742_19).abs() < 1e-9);
    }

    #[test]
    fn pairfinal_racer_local_velocities_match_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let r = &racers[1];
        let want = [
            ("local_velocity_right", 0.418_750_047_683_715_8),
            ("local_velocity_up", 0.000_662_297_010_421_752_9),
            ("local_velocity_forward", 5.730_618_476_867_676),
            ("local_angular_velocity_right", 2.533_345_764_277_328_3e-7),
            ("local_angular_velocity_up", -0.059_561_960_399_150_85),
            ("local_angular_velocity_forward", 0.006_936_023_943_126_202),
        ];
        for (key, w) in want {
            assert!((r[key].as_f64().unwrap() - w).abs() < 1e-9, "{key}");
        }
        assert_eq!(racers[0]["local_velocity_right"].as_f64(), Some(0.0));
        assert!(
            (racers[0]["local_velocity_forward"].as_f64().unwrap() - 0.157_382_279_634_475_7).abs()
                < 1e-9
        );
    }

    #[test]
    fn pairfinal_racer_previous_lateral_offset_matches_dump() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let want = [
            -2.393_887_996_673_584,
            1.519_333_958_625_793_5,
            -2.461_002_588_272_094_7,
            1.473_575_711_250_305_2,
            -2.540_210_485_458_374,
            1.540_208_816_528_320_3,
            -2.627_983_570_098_877,
            1.773_601_293_563_842_8,
        ];
        for (r, w) in racers.iter().zip(want) {
            assert!((r["previous_lateral_offset"].as_f64().unwrap() - w).abs() < 1e-9);
            assert_eq!(
                r["previous_lateral_offset"]
                    .as_f64()
                    .unwrap()
                    .is_sign_negative(),
                r["lateral_offset"].as_f64().unwrap().is_sign_negative()
            );
        }
    }

    #[test]
    fn pairfinal_racer_road_order_index_matches_road_nodes() {
        let state = golden();
        let racers = state.instance_objects("racers");
        assert_eq!(racers.len(), 8);
        let mut sorted: Vec<(u64, usize)> = racers
            .iter()
            .enumerate()
            .map(|(i, r)| (r["road_node"].as_u64().unwrap(), i))
            .collect();
        sorted.sort();
        for (order, (_, i)) in sorted.iter().enumerate() {
            assert_eq!(racers[*i]["road_order_index"].as_u64(), Some(order as u64));
        }
        let nodes: Vec<u64> = racers
            .iter()
            .map(|r| r["road_node"].as_u64().unwrap())
            .collect();
        assert_eq!(nodes, [1065, 1068, 1071, 1074, 1077, 1080, 1083, 1086]);
    }

    #[test]
    fn pairfinal_racer_info_matches_names_car_ids_and_extents() {
        let state = golden();
        let infos = state.instance_objects("racer_info");
        assert_eq!(infos.len(), 8);
        let names: Vec<_> = infos.iter().map(|r| r["name"].as_str().unwrap()).collect();
        assert_eq!(
            names,
            ["River", "Ace", "Bogey", "Scream", "Bully", "Gotcha", "Sleepy", "Wild 1"]
        );
        let catalogs: Vec<_> = infos
            .iter()
            .map(|r| r["car_catalog_id"].as_u64().unwrap())
            .collect();
        assert_eq!(catalogs, [16, 1, 31, 16, 14, 6, 16, 31]);
        let car_ids: Vec<_> = infos
            .iter()
            .map(|r| r["car_id"].as_u64().unwrap())
            .collect();
        assert_eq!(car_ids, [10, 7, 6, 10, 15, 0, 10, 6]);
        let slots: Vec<_> = infos
            .iter()
            .map(|r| r["driver_slot"].as_u64().unwrap())
            .collect();
        assert_eq!(slots, [0, 1, 2, 3, 4, 5, 6, 7]);
        let paint: Vec<_> = infos[0]["car_paint_color"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap())
            .collect();
        assert_eq!(paint, [198, 207, 210, 128]);
        assert!((infos[0]["body_extent_x"].as_f64().unwrap() - 0.999_999_94).abs() < 1e-7);
        assert!((infos[0]["body_extent_y"].as_f64().unwrap() - 0.629_094_18).abs() < 1e-7);
        assert!((infos[0]["body_extent_z"].as_f64().unwrap() - 2.234_999_9).abs() < 1e-6);
        let profiles: Vec<_> = infos
            .iter()
            .map(|r| r["ai_driver_profile_id"].as_u64().unwrap())
            .collect();
        assert_eq!(profiles, [0, 0, 5, 1, 3, 2, 4, 6]);
        let roster: Vec<_> = infos
            .iter()
            .map(|r| r["roster_flags"].as_u64().unwrap())
            .collect();
        assert_eq!(roster, [1, 2, 2, 2, 2, 2, 2, 2]);
    }

    #[test]
    fn pairfinal_camera_pose_full_prefix_fields_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        assert_eq!(cam["kind"].as_u64(), Some(2));
        assert_eq!(cam["slot"].as_u64(), Some(0));
        assert_eq!(cam["pitch_offset_turns"].as_f64(), Some(0.0));
        assert_eq!(cam["lens"].as_f64(), Some(0.0));
        let blend = cam["blend_to_kind"].as_array().unwrap();
        assert_eq!(blend.len(), 32);
        assert_eq!(blend[17].as_u64(), Some(1));
        assert_eq!(blend.iter().filter(|v| v.as_u64() == Some(1)).count(), 1);
        assert_eq!(cam["road_node"].as_u64(), Some(1065));
        assert_eq!(cam["road_node_override"].as_i64(), Some(-1));
        assert_eq!(cam["pitch_mode"].as_u64(), Some(2));
        assert_eq!(cam["look_at_target"].as_u64(), Some(0));
        let orbit_offset: Vec<f64> = cam["orbit_offset_local"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(orbit_offset, [0.0, 0.5, 0.75]);
        assert_eq!(cam["orbit_yaw_rad"].as_f64(), Some(0.0));
        for key in [
            "orbit_right_amplitude",
            "orbit_up_base",
            "orbit_forward_amplitude",
            "orbit_phase_step",
            "orbit_phase",
            "orbit_last_update_ms",
        ] {
            assert_eq!(cam[key].as_f64(), Some(0.0), "pairfinal kind2 {key}");
        }
        assert_eq!(cam["orbit_phase_period_ticks"].as_i64(), Some(0));
        assert_eq!(cam["orbit_phase_counter"].as_u64(), Some(0));
        assert_eq!(cam["blend_progress"].as_f64(), Some(0.0));
        assert_eq!(cam["blend_progress_step"].as_f64(), Some(0.0));
        assert_eq!(cam["blend_from_kind"].as_u64(), Some(0));
        assert_eq!(cam["blend_target_kind"].as_u64(), Some(0));
        let quat: Vec<f64> = cam["blend_start_orientation_quat"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(quat, [0.0, 0.0, 0.0, 0.0]);
        let offset: Vec<f64> = cam["blend_source_position_offset"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(offset, [0.0, 0.0, 0.0]);
        let overrides: Vec<_> = state.arrays["camera_override_slots"]
            .iter()
            .map(|v| v.as_u64().unwrap())
            .collect();
        assert_eq!(overrides, [0, 0]);
    }

    #[test]
    fn pairfinal_camera_pose_road_query_mirror_matches_racer_context() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        let racer = &state.instance_objects("racers")[0];
        for key in [
            "road_query_block_index",
            "road_query_point",
            "road_hit_vertex_0_ptr",
            "road_hit_vertex_1_ptr",
            "road_hit_vertex_2_ptr",
            "road_hit_vertex_3_ptr",
            "road_hit_normal",
            "road_hit_forward",
            "road_block_ptr",
            "road_polygon_indices_ptr",
            "road_polygon_ptr",
            "road_node_changed_flag",
            "road_polygon_changed_flag",
            "road_query_fallback_code",
        ] {
            assert_eq!(cam[key], racer[key], "camera pose road query mirror {key}");
        }
        assert_eq!(cam["road_query_block_index"].as_i64(), Some(133));
        assert_eq!(cam["road_query_fallback_code"].as_i64(), Some(0));
    }

    #[test]
    fn pairfinal_camera_pose_target_position_delta_matches_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        let delta: Vec<f64> = cam["target_position_delta"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(delta, [0.0, 0.0, -3.0]);
    }

    #[test]
    fn pairfinal_camera_pose_side_probe_and_timer_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        assert_eq!(cam["road_side_probe_offset"].as_f64(), Some(1.5));
        assert_eq!(cam["target_delta_refresh_timer"].as_u64(), Some(0));
        assert_eq!(cam["target_wrong_way_flag"].as_u64(), Some(0));
    }

    #[test]
    fn pairfinal_camera_pose_animation_fields_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        assert_eq!(cam["camera_animation_id"].as_i64(), Some(0));
        assert_eq!(cam["camera_animation_handle"].as_i64(), Some(0));
        assert_eq!(cam["kind17_transition_flag"].as_u64(), Some(0));
    }

    #[test]
    fn pairfinal_camera_pose_mode_flags_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        assert_eq!(cam["road_clamp_mode"].as_u64(), Some(2));
        assert_eq!(cam["camera_collision_enabled"].as_u64(), Some(0));
    }

    #[test]
    fn pairfinal_camera_pose_orientation_cache_and_animation_init_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        let quat: Vec<f64> = cam["cached_orientation_quat"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_f64().unwrap())
            .collect();
        assert_eq!(quat, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(cam["cached_orientation_valid"].as_u64(), Some(0));
        assert_eq!(cam["cached_orientation_blend"].as_f64(), Some(0.0));
        assert_eq!(cam["camera_animation_initialized"].as_u64(), Some(0));
    }

    #[test]
    fn pairfinal_camera_pose_lens_distance_and_lane_side_match_dump() {
        let state = golden();
        let cam = &state.instances["camera_pose"][0];
        assert_eq!(cam["lens_distance_scale"].as_f64(), Some(0.0));
        assert_eq!(cam["road_lane_side_flag"].as_u64(), Some(0));
        assert_eq!(cam["lens"].as_f64(), Some(0.0));
        assert_eq!(cam["position_change_hold_flag"].as_u64(), Some(0));
    }

    #[test]
    fn pairfinal_fog_regions_match_dump_table() {
        let state = golden();
        let regions = state.instance_objects("fog_regions");
        assert_eq!(regions.len(), 4);
        let first = regions[0];
        assert_eq!(first["start_b"].as_u64(), Some(200));
        assert_eq!(first["start_g"].as_u64(), Some(150));
        assert_eq!(first["start_r"].as_u64(), Some(150));
        assert_eq!(first["start_density"].as_u64(), Some(30));
        assert_eq!(first["center_density"].as_u64(), Some(90));
        assert_eq!(first["start_node"].as_u64(), Some(850));
        assert_eq!(first["center_node"].as_u64(), Some(910));
        assert_eq!(first["end_node"].as_u64(), Some(1000));
        let second = regions[1];
        assert_eq!(second["center_density"].as_u64(), Some(50));
        assert_eq!(second["start_node"].as_u64(), Some(1000));
        assert_eq!(second["center_node"].as_u64(), Some(1066));
        assert_eq!(second["end_node"].as_u64(), Some(1086));
        let third = regions[2];
        assert_eq!(third["center_r"].as_u64(), Some(200));
        assert_eq!(third["center_g"].as_u64(), Some(180));
        assert_eq!(third["center_b"].as_u64(), Some(100));
        assert_eq!(third["center_density"].as_u64(), Some(80));
    }
}
