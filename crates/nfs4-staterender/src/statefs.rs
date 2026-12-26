//! Reader for the Round-732 standard state filesystem (`gold_state/tickNNN`).
//!
//! Schema reference: `docs/STATE_FILESYSTEM.md` + `docs/schema/*.schema.json`
//! (R732, `nfs4-state-dump convert`).  This module deliberately reads the
//! numeric JSON files directly instead of the transitional R725 overlay.
//!
//! The files consumed here are the ones the stock engine takes after a
//! lossless conversion to its legacy env input surface: `manifest.json,
//! frame.json, camera.json, racers.json, cloud.json, hud.json`.
//!
//! Round736: `geometry/{owncar,rivals,mirror}.json` and their referenced
//! `textures/*.fsh` are also consumed directly by `nfs4-engine` — the state
//! directory is passed as `NFS4_GOLD_STATE_DIR`, and the engine parses the
//! geometry JSON and uploads the FSH texels itself (`gold_state_runtime.rs`),
//! replacing the baked R725 geometry tables / RDC PNG shadows.  The engine's
//! baked data remains the fallback when the env is unset.  `globals.json /
//! view.json / rng.json / weather.json` are still only manifest-verified.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::sha256::sha256_hex;

#[derive(Debug, Clone, Deserialize)]
pub struct ManifestFile {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
    #[serde(default)]
    pub schema: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub tick: u64,
    #[serde(default)]
    pub start_tick: u64,
    #[serde(default)]
    pub started: Option<bool>,
    #[serde(default)]
    pub files: Vec<ManifestFile>,
    #[serde(default)]
    pub generator: Option<String>,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub frame: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Frame {
    #[serde(default)]
    pub schema: String,
    pub tick: u64,
    pub start_tick: u64,
    #[serde(default)]
    pub limit_tick: Option<u64>,
    #[serde(default)]
    pub limit_tick_68: Option<u64>,
    #[serde(default)]
    pub started: Option<bool>,
    #[serde(default)]
    pub countdown_s: Option<f64>,
    #[serde(default)]
    pub race_time_s: Option<f64>,
    #[serde(default)]
    pub ticks_per_second: Option<u32>,
    #[serde(default)]
    pub screen_rect: Option<[u32; 4]>,
    #[serde(default)]
    pub viewport: Option<Viewport>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Camera {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub tick: Option<u64>,
    pub kind: Option<u32>,
    pub pos: [f32; 3],
    #[serde(default)]
    pub right: Option<[f32; 3]>,
    #[serde(default)]
    pub up: Option<[f32; 3]>,
    #[serde(default)]
    pub forward: Option<[f32; 3]>,
    #[serde(default)]
    pub lens: Option<f32>,
    #[serde(default)]
    pub camera_ptr: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Racer {
    pub index: u32,
    #[serde(default)]
    pub ptr: Option<String>,
    pub pos: [f32; 3],
    pub raw_u32: Vec<u32>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub grid_slot: Option<u32>,
    #[serde(default)]
    pub rank: Option<u32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Racers {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub tick: Option<u64>,
    #[serde(default)]
    pub count: Option<u32>,
    pub racers: Vec<Racer>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CloudGrid {
    pub n: u32,
    pub points: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CloudScroll {
    pub u_bits: u32,
    pub v_bits: u32,
    #[serde(default)]
    pub step_v_bits: Option<u32>,
    #[serde(default)]
    pub u: Option<f64>,
    #[serde(default)]
    pub v: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CloudCell {
    pub index: u32,
    #[serde(default)]
    pub col: Option<u32>,
    #[serde(default)]
    pub row: Option<u32>,
    pub color: u32,
    pub pos_bits: [u32; 3],
    pub uv_bits: [u32; 2],
}

#[derive(Debug, Clone, Deserialize)]
pub struct Cloud {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub tick: Option<u64>,
    pub grid: CloudGrid,
    pub scroll: CloudScroll,
    #[serde(default)]
    pub grid_bytes: Option<u64>,
    #[serde(default)]
    pub grid_sha256: Option<String>,
    pub cells: Vec<CloudCell>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Opponent {
    #[serde(default)]
    pub grid_slot: Option<u32>,
    #[serde(default)]
    pub rank: Option<u32>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub paint_hsv: Option<Vec<u8>>,
    #[serde(default)]
    pub color: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Hud {
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub tick: Option<u64>,
    #[serde(default)]
    pub canvas_width: Option<f32>,
    #[serde(default)]
    pub map_mode: Option<u32>,
    #[serde(default)]
    pub best_lap_ticks: Option<u64>,
    #[serde(default)]
    pub gear_byte: Option<u32>,
    #[serde(default)]
    pub opponents: Vec<Opponent>,
}

/// A loaded `gold_state/tickNNN` directory.
#[derive(Debug, Clone)]
pub struct StateFs {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub frame: Frame,
    pub camera: Camera,
    pub racers: Racers,
    pub cloud: Cloud,
    pub hud: Hud,
}

#[derive(Debug, Clone, Serialize)]
pub struct ManifestCheck {
    pub checked: bool,
    pub listed_files: usize,
    pub verified_files: usize,
    pub total_bytes: u64,
    pub problems: Vec<String>,
}

impl StateFs {
    pub fn tick(&self) -> u64 {
        self.frame.tick
    }

    /// Load every file this tool understands.  Parsing is strict about fields
    /// it uses (missing/typo fields fail with the file path) and ignores the
    /// extra provenance fields of the schema.
    pub fn load(root: &Path) -> Result<Self> {
        let root = root.to_path_buf();
        let read = |name: &str| -> Result<Vec<u8>> {
            let p = root.join(name);
            fs::read(&p).with_context(|| format!("read gold_state file {}", p.display()))
        };
        let parse = |name: &str, bytes: &[u8]| -> Result<Value> {
            serde_json::from_slice(bytes)
                .with_context(|| format!("parse gold_state file {}", root.join(name).display()))
        };
        let manifest: Manifest =
            serde_json::from_value(parse("manifest.json", &read("manifest.json")?)?)
                .context("manifest.json does not match the gold_state manifest schema")?;
        let frame: Frame = serde_json::from_value(parse("frame.json", &read("frame.json")?)?)
            .context("frame.json does not match the gold_state frame schema")?;
        let camera: Camera = serde_json::from_value(parse("camera.json", &read("camera.json")?)?)
            .context("camera.json does not match the gold_state camera schema")?;
        let racers: Racers = serde_json::from_value(parse("racers.json", &read("racers.json")?)?)
            .context("racers.json does not match the gold_state racers schema")?;
        let cloud: Cloud = serde_json::from_value(parse("cloud.json", &read("cloud.json")?)?)
            .context("cloud.json does not match the gold_state cloud schema")?;
        let hud: Hud = serde_json::from_value(parse("hud.json", &read("hud.json")?)?)
            .context("hud.json does not match the gold_state hud schema")?;
        Ok(Self {
            root,
            manifest,
            frame,
            camera,
            racers,
            cloud,
            hud,
        })
    }

    /// Structural checks that do not need the manifest digests.
    pub fn check_structure(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for (name, schema) in [
            ("manifest.json", &self.manifest.schema),
            ("frame.json", &self.frame.schema),
            ("camera.json", &self.camera.schema),
            ("racers.json", &self.racers.schema),
            ("cloud.json", &self.cloud.schema),
            ("hud.json", &self.hud.schema),
        ] {
            if schema.is_empty() {
                problems.push(format!("{name}: missing schema"));
            } else if !schema.starts_with("nfs4-gold-state.") {
                problems.push(format!("{name}: unexpected schema {schema:?}"));
            }
        }
        if self.manifest.tick != self.frame.tick {
            problems.push(format!(
                "tick mismatch: manifest.tick={} frame.tick={}",
                self.manifest.tick, self.frame.tick
            ));
        }
        if self.manifest.start_tick != self.frame.start_tick {
            problems.push(format!(
                "start_tick mismatch: manifest={} frame={}",
                self.manifest.start_tick, self.frame.start_tick
            ));
        }
        if let Some(t) = self.camera.tick {
            if t != self.frame.tick {
                problems.push(format!("camera.tick={t} != frame.tick={}", self.frame.tick));
            }
        }
        if let Some(t) = self.racers.tick {
            if t != self.frame.tick {
                problems.push(format!("racers.tick={t} != frame.tick={}", self.frame.tick));
            }
        }
        if let Some(t) = self.cloud.tick {
            if t != self.frame.tick {
                problems.push(format!("cloud.tick={t} != frame.tick={}", self.frame.tick));
            }
        }
        if let Some(t) = self.hud.tick {
            if t != self.frame.tick {
                problems.push(format!("hud.tick={t} != frame.tick={}", self.frame.tick));
            }
        }

        match self.racers.count {
            Some(c) if c as usize != self.racers.racers.len() => problems.push(format!(
                "racers.count={c} but racers.len()={}",
                self.racers.racers.len()
            )),
            _ => {}
        }
        if self.racers.racers.len() != 8 {
            problems.push(format!(
                "engine overlay needs exactly 8 racers, got {}",
                self.racers.racers.len()
            ));
        }
        for (i, r) in self.racers.racers.iter().enumerate() {
            if r.index != i as u32 {
                problems.push(format!("racers[{i}].index={} (expected {i})", r.index));
            }
            if r.raw_u32.len() != 0xAD4 / 4 {
                problems.push(format!(
                    "racers[{i}].raw_u32 has {} words, expected {} (0xAD4 bytes)",
                    r.raw_u32.len(),
                    0xAD4 / 4
                ));
            }
        }
        for (i, r) in self.racers.racers.iter().enumerate() {
            if r.pos.iter().any(|v| !v.is_finite()) {
                problems.push(format!("racers[{i}].pos is not finite"));
            }
        }

        if self.cloud.grid.n != 13 || self.cloud.grid.points != 169 {
            problems.push(format!(
                "cloud.grid n={} points={} (expected 13/169)",
                self.cloud.grid.n, self.cloud.grid.points
            ));
        }
        if self.cloud.cells.len() != 169 {
            problems.push(format!(
                "cloud.cells has {} entries (expected 169)",
                self.cloud.cells.len()
            ));
        }
        let mut seen = BTreeSet::new();
        for (k, c) in self.cloud.cells.iter().enumerate() {
            if c.index as usize != k {
                problems.push(format!("cloud.cells[{k}].index={} (expected {k})", c.index));
            }
            if !seen.insert(c.index) {
                problems.push(format!("cloud.cells: duplicate index {}", c.index));
            }
            if let (Some(col), Some(row)) = (c.col, c.row) {
                if col >= 13 || row >= 13 || col * 13 + row != c.index {
                    problems.push(format!(
                        "cloud.cells[{k}] col={col} row={row} index={} (expected col*13+row)",
                        c.index
                    ));
                }
            }
        }

        if self.hud.opponents.len() != 8 {
            problems.push(format!(
                "hud.opponents has {} rows (engine expects 8)",
                self.hud.opponents.len()
            ));
        }
        if let Some([x, y, w, h]) = self.frame.screen_rect {
            if let Some(vp) = &self.frame.viewport {
                if w > 0 && h > 0 && (vp.width != w || vp.height != h) {
                    problems.push(format!(
                        "frame.viewport {}x{} != screen_rect {w}x{h} (origin {x},{y})",
                        vp.width, vp.height
                    ));
                }
            }
        }
        problems
    }

    /// Verify every manifest-listed file (byte size + SHA-256).  Entries are
    /// resolved relative to the state directory; paths escaping `root` are
    /// rejected.
    pub fn check_manifest(&self) -> ManifestCheck {
        let mut out = ManifestCheck {
            checked: true,
            listed_files: self.manifest.files.len(),
            verified_files: 0,
            total_bytes: 0,
            problems: Vec::new(),
        };
        if self.manifest.files.is_empty() {
            out.problems
                .push("manifest.files is empty (nothing to verify)".to_string());
        }
        let canonical_root = fs::canonicalize(&self.root).ok();
        for f in &self.manifest.files {
            let rel = Path::new(&f.path);
            if rel.is_absolute()
                || rel.components().any(|c| {
                    matches!(
                        c,
                        std::path::Component::Prefix(_)
                            | std::path::Component::RootDir
                            | std::path::Component::ParentDir
                    )
                })
            {
                out.problems
                    .push(format!("manifest path escapes state dir: {}", f.path));
                continue;
            }
            let path = self.root.join(rel);
            if let (Some(root), Ok(canonical)) =
                (canonical_root.as_ref(), fs::canonicalize(&path))
            {
                if !canonical.starts_with(root) {
                    out.problems
                        .push(format!("manifest path escapes state dir: {}", f.path));
                    continue;
                }
            }
            match fs::read(&path) {
                Ok(bytes) => {
                    let n = bytes.len() as u64;
                    out.total_bytes += n;
                    if n != f.bytes {
                        out.problems
                            .push(format!("{}: size {} != manifest {}", f.path, n, f.bytes));
                        continue;
                    }
                    let digest = sha256_hex(&bytes);
                    if !digest.eq_ignore_ascii_case(&f.sha256) {
                        out.problems.push(format!(
                            "{}: sha256 {digest} != manifest {}",
                            f.path, f.sha256
                        ));
                        continue;
                    }
                    out.verified_files += 1;
                }
                Err(e) => out.problems.push(format!("{}: cannot read: {e}", f.path)),
            }
        }
        out
    }

    /// Rebuild the 4056-byte transitional cloud grid file from `cloud.json`
    /// (`pos_bits` then `uv_bits + color`, both in index order).  This is the
    /// byte layout `sky::cloud_layer_draws_captured_file` reads; the
    /// reconstruction is checked against `cloud.grid_sha256` when present.
    pub fn cloud_grid_bytes(&self) -> Result<Vec<u8>> {
        let n = 169usize;
        if self.cloud.cells.len() != n {
            bail!(
                "cloud.json: expected {n} cells, got {}",
                self.cloud.cells.len()
            );
        }
        let mut cells: Vec<&CloudCell> = self.cloud.cells.iter().collect();
        cells.sort_by_key(|c| c.index);
        for (k, c) in cells.iter().enumerate() {
            if c.index as usize != k {
                bail!("cloud.json: cell index {k} missing (found {})", c.index);
            }
        }
        let mut out = Vec::with_capacity(n * 24);
        for c in &cells {
            for w in c.pos_bits {
                out.extend_from_slice(&w.to_le_bytes());
            }
        }
        for c in &cells {
            for w in c.uv_bits {
                out.extend_from_slice(&w.to_le_bytes());
            }
            out.extend_from_slice(&c.color.to_le_bytes());
        }
        if let Some(expected) = &self.cloud.grid_sha256 {
            let got = sha256_hex(&out);
            if !got.eq_ignore_ascii_case(expected) {
                bail!(
                    "reconstructed cloud grid sha256 {got} != cloud.grid_sha256 {expected} \
                     (cells are not the exact captured grid?)"
                );
            }
        }
        Ok(out)
    }
}

/// Hex of the raw little-endian bytes of `words` (the `raw_ad4` memory-dump
/// order the stock overlay parser expects), not of the numeric word value.
pub fn hex_u32_words(words: &[u32]) -> String {
    let mut s = String::with_capacity(words.len() * 8);
    for w in words {
        for b in w.to_le_bytes() {
            use std::fmt::Write as _;
            let _ = write!(s, "{b:02x}");
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(k: usize) -> CloudCell {
        CloudCell {
            index: k as u32,
            col: Some((k / 13) as u32),
            row: Some((k % 13) as u32),
            color: 0xAABB_0000u32.wrapping_add(k as u32),
            pos_bits: [k as u32, k as u32 + 1000, k as u32 + 2000],
            uv_bits: [k as u32 + 3000, k as u32 + 4000],
        }
    }

    fn fake_state() -> StateFs {
        let cells = (0..169).map(cell).collect::<Vec<_>>();
        StateFs {
            root: PathBuf::from("."),
            manifest: Manifest {
                schema: "nfs4-gold-state.manifest@1".into(),
                tick: 451,
                start_tick: 512,
                started: Some(false),
                files: vec![],
                generator: None,
                format: None,
                frame: None,
            },
            frame: Frame {
                schema: "nfs4-gold-state.frame@1".into(),
                tick: 451,
                start_tick: 512,
                limit_tick: Some(0),
                limit_tick_68: Some(224),
                started: Some(false),
                countdown_s: Some(0.953125),
                race_time_s: None,
                ticks_per_second: Some(64),
                screen_rect: Some([0, 0, 3840, 2160]),
                viewport: Some(Viewport {
                    width: 3840,
                    height: 2160,
                }),
            },
            camera: Camera {
                schema: "nfs4-gold-state.camera@1".into(),
                tick: Some(451),
                kind: Some(3),
                pos: [1.0, 2.0, 3.0],
                right: Some([1.0, 0.0, 0.0]),
                up: Some([0.0, 1.0, 0.0]),
                forward: Some([0.0, 0.0, 1.0]),
                lens: Some(0.0),
                camera_ptr: Some("0x65b350".into()),
            },
            racers: Racers {
                schema: "nfs4-gold-state.racers@1".into(),
                tick: Some(451),
                count: Some(8),
                racers: (0..8)
                    .map(|i| Racer {
                        index: i,
                        ptr: Some(format!("0x{:x}", 0x661d98 + i * 0x100)),
                        pos: [i as f32, 2.0, 3.0],
                        raw_u32: (0..693).map(|k| i * 1000 + k).collect(),
                        name: Some(format!("r{i}")),
                        grid_slot: Some(i),
                        rank: Some(i),
                    })
                    .collect(),
            },
            cloud: Cloud {
                schema: "nfs4-gold-state.cloud@1".into(),
                tick: Some(451),
                grid: CloudGrid { n: 13, points: 169 },
                scroll: CloudScroll {
                    u_bits: 0x340d_6ed5,
                    v_bits: 0x3f2d_2f48,
                    step_v_bits: Some(0x3ac4_9ba6),
                    u: None,
                    v: None,
                },
                grid_bytes: Some(4056),
                grid_sha256: None,
                cells,
            },
            hud: Hud {
                schema: "nfs4-gold-state.hud@1".into(),
                tick: Some(451),
                canvas_width: Some(2880.0),
                map_mode: Some(1),
                best_lap_ticks: Some(6006),
                gear_byte: Some(1),
                opponents: (0..8)
                    .map(|i| Opponent {
                        grid_slot: Some(i),
                        rank: Some(i),
                        name: Some(format!("r{i}")),
                        paint_hsv: Some(vec![i as u8, 10, 20]),
                        color: None,
                    })
                    .collect(),
            },
        }
    }

    #[test]
    fn structure_of_fake_state_is_valid() {
        let s = fake_state();
        assert_eq!(s.check_structure(), Vec::<String>::new());
    }

    #[test]
    fn structure_detects_tick_mismatch_and_bad_cells() {
        let mut s = fake_state();
        s.camera.tick = Some(452);
        s.cloud.cells[3].index = 7;
        let p = s.check_structure();
        assert!(p.iter().any(|x| x.contains("camera.tick")));
        assert!(p.iter().any(|x| x.contains("cloud.cells[3]")));
    }

    #[test]
    fn grid_layout_is_index_ordered_pos_then_uvcolor() {
        let s = fake_state();
        let bytes = s.cloud_grid_bytes().unwrap();
        assert_eq!(bytes.len(), 4056);
        let le = |o: usize| u32::from_le_bytes(bytes[o..o + 4].try_into().unwrap());
        assert_eq!(le(0), 0);
        assert_eq!(le(4), 1000);
        assert_eq!(le(168 * 12), 168);
        // uv/color block starts at 169*12 = 2028
        assert_eq!(le(2028), 3000);
        assert_eq!(le(2032), 4000);
        assert_eq!(le(2036), 0xAABB_0000);
        assert_eq!(le(2028 + 168 * 12 + 8), 0xAABB_0000 + 168);
    }

    #[test]
    fn hex_words_are_little_endian_byte_order() {
        assert_eq!(hex_u32_words(&[0x04030201, 0xAABBCCDD]), "01020304ddccbbaa");
    }

    #[test]
    fn manifest_check_reports_size_and_sha_mismatches() {
        let dir = std::env::temp_dir().join(format!(
            "nfs4_staterender_manifest_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("a.json"), b"{\"x\":1}").unwrap();
        let mut s = fake_state();
        s.root = dir.clone();
        s.manifest.files = vec![
            ManifestFile {
                path: "a.json".into(),
                bytes: 7,
                sha256: sha256_hex(b"{\"x\":1}"),
                schema: None,
            },
            ManifestFile {
                path: "missing.json".into(),
                bytes: 0,
                sha256: sha256_hex(b""),
                schema: None,
            },
        ];
        let c = s.check_manifest();
        assert_eq!(c.listed_files, 2);
        assert_eq!(c.verified_files, 1);
        assert!(c.problems.iter().any(|p| p.contains("missing.json")));
        let _ = fs::remove_dir_all(&dir);
    }
}
