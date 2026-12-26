use super::*;

/// Decode an RGBA8 PNG out of the stage-1 `journal_extract` output for the
/// memory-derived start-light atlas probe (`NFS4_START_LIGHT_ATLAS`).
pub(crate) fn load_rgba_png(path: &std::path::Path) -> anyhow::Result<(u32, u32, Vec<u8>)> {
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
pub(crate) fn load_fsh_archive(data: &GameData, rel: &str) -> Option<nfs4_assets::fsh::FshArchive> {
    let raw = data.read(rel).ok()?;
    let bytes = if nfs4_assets::is_qfs(&raw) {
        nfs4_assets::decompress_qfs(&raw).ok()?
    } else {
        raw
    };
    nfs4_assets::fsh::parse(&bytes).ok()
}

pub(crate) fn fsh_image<'a>(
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
pub(crate) fn quantise_hud_atlas_4444(src: &[u8]) -> Option<Vec<u8>> {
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

pub(crate) fn retail_hud_atlas_base(data: &GameData) -> Option<(u32, u32, Vec<u8>)> {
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
pub(crate) fn quantise_hud_glow_glw3(src: &[u8]) -> Option<Vec<u8>> {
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

pub(crate) fn retail_hud_glow(data: &GameData) -> Option<(u32, u32, Vec<u8>)> {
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
pub(crate) fn repo_root_from_dot_git(git_entry: &std::path::Path) -> Option<std::path::PathBuf> {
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
pub(crate) fn retail_hud_texture_dir() -> Option<std::path::PathBuf> {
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
pub(crate) fn owncar_r725_replay_tick() -> Option<&'static str> {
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
pub(crate) fn rival_r725_replay_tick() -> Option<&'static str> {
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
pub(crate) fn retail_owncar_texture_dir() -> Option<std::path::PathBuf> {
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
pub(crate) fn retail_rival_texture_dir() -> Option<std::path::PathBuf> {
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
pub(crate) fn alloc_png_texture_raw(thrash: &mut ThrashDriver, path: &std::path::Path) -> Option<Texture> {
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
pub(crate) fn journal_snapshot_replication_fix(rgba: &mut [u8]) -> bool {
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

pub(crate) fn alloc_png_texture(thrash: &mut ThrashDriver, path: &std::path::Path) -> Option<Texture> {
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
