use super::*;

impl Engine {

    /// Round736: load the active tick's standard `gold_state` geometry +
    /// textures through `NFS4_GOLD_STATE_DIR`.  Only the standard files
    /// (`geometry/*.json`, `textures/*.fsh`) are read — no R725 arrays or
    /// RDC-readback PNG shadows.  On any problem this returns `None` so the
    /// baked R725 path keeps rendering (documented fallback).
    pub(crate) fn load_gold_state_replay(&mut self) -> Option<gold_state_runtime::GoldStateReplay> {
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
    pub(crate) fn upload_gold_texture_refs(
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

    pub(crate) fn upload_gold_state_replay(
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
    pub(crate) fn draw_owncar_r725_replay(&mut self, tick: &str, _lw: f32, lh: f32) -> Result<()> {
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
    pub(crate) fn draw_rival_r725_replay(&mut self, tick: &str, _lw: f32, lh: f32) -> Result<()> {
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
    pub(crate) fn draw_plate(&mut self, vp: &glam::Mat4, lw: f32, lh: f32) -> Result<()> {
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
}
