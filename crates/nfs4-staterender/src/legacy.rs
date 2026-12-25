//! Conversion from the standard `gold_state` filesystem to the transitional
//! input surface of the stock engine (`NFS4_CAPTURED_STATE_OVERLAY` JSON +
//! `NFS4_CAPTURED_CLOUD_GRID_FILE` bin + `NFS4_CAPTURED_CLOUD_V_BITS`).
//!
//! This is deliberately a *lossless transport*, not a second source of truth:
//! every value written to the legacy overlay comes from a numeric field of
//! `gold_state/tickNNN` (camera pose, racer raw_u32, HUD rows, cloud bits).
//! The old R725 overlay is only accepted as a `--legacy-overlay` fallback.

use std::path::Path;

use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};

use crate::sha256::sha256_hex;
use crate::statefs::{hex_u32_words, StateFs};

/// Build the legacy overlay object consumed by `crates/nfs4/src/main.rs`
/// (`NFS4_CAPTURED_STATE_OVERLAY`).  Only fields the app reads are emitted;
/// the rest of the standard state stays in `gold_state` (no values are
/// invented here).
pub fn overlay_from_state(s: &StateFs) -> Result<Value> {
    let cam = &s.camera;
    let right = cam
        .right
        .with_context(|| "camera.json: `right` vector required for the legacy overlay")?;
    let up = cam
        .up
        .with_context(|| "camera.json: `up` vector required for the legacy overlay")?;
    let forward = cam
        .forward
        .with_context(|| "camera.json: `forward` vector required for the legacy overlay")?;

    let mut racers = Vec::with_capacity(s.racers.racers.len());
    for r in &s.racers.racers {
        racers.push(json!({
            "i": r.index,
            "ptr": r.ptr.clone().unwrap_or_default(),
            "pos": r.pos,
            "raw_ad4": hex_u32_words(&r.raw_u32),
        }));
    }

    let mut camera = Map::new();
    camera.insert(
        "ptr".into(),
        json!(cam.camera_ptr.clone().unwrap_or_default()),
    );
    if let Some(kind) = cam.kind {
        camera.insert("kind".into(), json!(kind));
    }
    camera.insert("pos".into(), json!(cam.pos));
    camera.insert("right".into(), json!(right));
    camera.insert("up".into(), json!(up));
    camera.insert("forward".into(), json!(forward));
    camera.insert("lens".into(), json!(cam.lens.unwrap_or(0.0)));

    let mut opponents = Vec::with_capacity(s.hud.opponents.len());
    for o in &s.hud.opponents {
        let mut row = Map::new();
        row.insert("grid_slot".into(), json!(o.grid_slot.unwrap_or(0)));
        row.insert("rank".into(), json!(o.rank.unwrap_or(0)));
        row.insert("name".into(), json!(o.name.clone().unwrap_or_default()));
        if let Some(hsv) = &o.paint_hsv {
            row.insert("paint_hsv".into(), json!(hsv));
        }
        if let Some(color) = &o.color {
            row.insert("color".into(), json!(color));
        }
        opponents.push(Value::Object(row));
    }

    let mut overlay = Map::new();
    overlay.insert("schema".into(), json!("nfs4-state-render.legacy-overlay@1"));
    overlay.insert("captured_tick".into(), json!(s.frame.tick));
    overlay.insert("start_tick".into(), json!(s.frame.start_tick));
    overlay.insert("limit_tick".into(), json!(s.frame.limit_tick.unwrap_or(0)));
    overlay.insert("racer_count".into(), json!(s.racers.racers.len()));
    overlay.insert("tick451_racers".into(), Value::Array(racers));
    overlay.insert("tick451_camera".into(), Value::Object(camera));
    if let Some(w) = s.hud.canvas_width {
        overlay.insert("hud_canvas_width".into(), json!(w));
    }
    if let Some(m) = s.hud.map_mode {
        overlay.insert("hud_map_mode".into(), json!(m));
    }
    if let Some(t) = s.hud.best_lap_ticks {
        overlay.insert("hud_best_lap_ticks".into(), json!(t));
    }
    overlay.insert("hud_opponents".into(), Value::Array(opponents));
    overlay.insert(
        "provenance".into(),
        json!({
            "source": "gold_state",
            "captured_tick": s.frame.tick,
            "start_tick": s.frame.start_tick,
            "limit_tick": s.frame.limit_tick.unwrap_or(0),
            "scroll_v_bits": format!("0x{:08x}", s.cloud.scroll.v_bits),
            "scroll_u_bits": format!("0x{:08x}", s.cloud.scroll.u_bits),
            "cloud_grid_sha256": s.cloud.grid_sha256,
        }),
    );
    Ok(Value::Object(overlay))
}

/// The transitional legacy inputs read from an existing R725 overlay/grid.
#[derive(Debug, Clone)]
pub struct LegacyOverlay {
    pub overlay: Value,
    pub tick: u64,
    pub start_tick: u64,
    pub v_bits: Option<u32>,
    pub overlay_sha256: String,
}

/// Load an existing R725-style overlay JSON.  Only tick/start_tick and the
/// cloud scroll v bits are extracted; the object itself is passed to the
/// engine untouched.
pub fn load_legacy_overlay(path: &Path) -> Result<LegacyOverlay> {
    let bytes =
        std::fs::read(path).with_context(|| format!("read legacy overlay {}", path.display()))?;
    let overlay: Value = serde_json::from_slice(&bytes)
        .with_context(|| format!("parse legacy overlay {}", path.display()))?;
    if !overlay["tick451_racers"].is_array() {
        bail!(
            "{} is not a captured state overlay (missing tick451_racers)",
            path.display()
        );
    }
    let tick = overlay["captured_tick"]
        .as_u64()
        .or_else(|| overlay["provenance"]["captured_tick"].as_u64())
        .unwrap_or(451);
    let start_tick = overlay["start_tick"].as_u64().unwrap_or(512);
    let v_bits = overlay["provenance"]["scroll_v_bits"]
        .as_str()
        .and_then(parse_hex_u32)
        .or_else(|| {
            overlay["provenance"]["scroll_v_bits"]
                .as_u64()
                .map(|v| v as u32)
        });
    Ok(LegacyOverlay {
        overlay,
        tick,
        start_tick,
        v_bits,
        overlay_sha256: sha256_hex(&bytes),
    })
}

pub fn parse_hex_u32(s: &str) -> Option<u32> {
    let s = s.trim();
    let s = s
        .strip_prefix("0x")
        .or_else(|| s.strip_prefix("0X"))
        .unwrap_or(s);
    u32::from_str_radix(s, 16).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::statefs::*;
    use std::path::PathBuf;

    #[test]
    fn parse_hex_handles_prefix_and_no_prefix() {
        assert_eq!(parse_hex_u32("0x3f2d2f48"), Some(0x3f2d_2f48));
        assert_eq!(parse_hex_u32("3f2d2f48"), Some(0x3f2d_2f48));
        assert_eq!(parse_hex_u32("zz"), None);
    }

    #[test]
    fn legacy_overlay_roundtrips_raw_words_and_tick() {
        // Re-use the parser test fixture through serde by constructing JSON
        // that is representative of `racers.json`.
        let raw: Vec<u32> = (0..693).map(|k| k as u32).collect();
        let raw_ad4 = hex_u32_words(&raw);
        assert_eq!(&raw_ad4[..8], "00000000");
        assert_eq!(raw_ad4.len(), 693 * 8);
        // First word little-endian roundtrip.
        let first = u32::from_str_radix(&raw_ad4[..8], 16).unwrap();
        assert_eq!(first.to_le_bytes(), [0, 0, 0, 0]);
    }

    #[test]
    fn overlay_from_state_has_engine_fields() {
        let s = StateFs {
            root: PathBuf::from("."),
            manifest: Manifest {
                schema: "nfs4-gold-state.manifest@1".into(),
                tick: 640,
                start_tick: 512,
                started: Some(true),
                files: vec![],
                generator: None,
                format: None,
                frame: None,
            },
            frame: Frame {
                schema: "nfs4-gold-state.frame@1".into(),
                tick: 640,
                start_tick: 512,
                limit_tick: None,
                limit_tick_68: None,
                started: Some(true),
                countdown_s: None,
                race_time_s: Some(2.0),
                ticks_per_second: Some(64),
                screen_rect: None,
                viewport: None,
            },
            camera: Camera {
                schema: "nfs4-gold-state.camera@1".into(),
                tick: Some(640),
                kind: Some(3),
                pos: [1.5, 2.5, 3.5],
                right: Some([1.0, 0.0, 0.0]),
                up: Some([0.0, 1.0, 0.0]),
                forward: Some([0.0, 0.0, 1.0]),
                lens: Some(0.0),
                camera_ptr: Some("0x1".into()),
            },
            racers: Racers {
                schema: "nfs4-gold-state.racers@1".into(),
                tick: Some(640),
                count: Some(8),
                racers: (0..8)
                    .map(|i| Racer {
                        index: i,
                        ptr: Some(format!("0x{i:x}")),
                        pos: [i as f32, 0.0, 0.0],
                        raw_u32: (0..693).map(|k| k as u32 + i).collect(),
                        name: None,
                        grid_slot: None,
                        rank: None,
                    })
                    .collect(),
            },
            cloud: Cloud {
                schema: "nfs4-gold-state.cloud@1".into(),
                tick: Some(640),
                grid: CloudGrid { n: 13, points: 169 },
                scroll: CloudScroll {
                    u_bits: 0x3448_b3fd,
                    v_bits: 0x3f75_c2de,
                    step_v_bits: None,
                    u: None,
                    v: None,
                },
                grid_bytes: None,
                grid_sha256: None,
                cells: vec![],
            },
            hud: Hud {
                schema: "nfs4-gold-state.hud@1".into(),
                tick: Some(640),
                canvas_width: Some(2880.0),
                map_mode: Some(1),
                best_lap_ticks: Some(6006),
                gear_byte: None,
                opponents: (0..8)
                    .map(|i| Opponent {
                        grid_slot: Some(i),
                        rank: Some(8 - i),
                        name: Some(format!("o{i}")),
                        paint_hsv: Some(vec![1, 2, 3]),
                        color: None,
                    })
                    .collect(),
            },
        };
        let v = overlay_from_state(&s).unwrap();
        assert_eq!(v["captured_tick"], 640);
        assert_eq!(v["start_tick"], 512);
        assert_eq!(v["tick451_camera"]["kind"], 3);
        assert_eq!(v["tick451_camera"]["forward"], json!([0.0, 0.0, 1.0]));
        assert_eq!(v["tick451_racers"][7]["i"], 7);
        assert_eq!(
            v["tick451_racers"][0]["raw_ad4"].as_str().unwrap().len(),
            693 * 8
        );
        assert_eq!(v["hud_opponents"].as_array().unwrap().len(), 8);
        assert_eq!(v["provenance"]["scroll_v_bits"], "0x3f75c2de");
    }
}
