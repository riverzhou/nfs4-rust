# pairfinal journal HUD textures (tracked test evidence)

The two gold-standard countdown/HUD frames need the 220 CPU-shadow HUD textures that
the R725 replay path loads (`retail_hud_texture_dir`).  They are normally produced by
`nfs4-tools journal_extract` from `build/rdc/pairfinal.full.bin` (the 877 MB full-process
dump, gitignored/local) into `build/recon/extracted/pairfinal_phase1/journal/textures`.
To make the standard `gold_state → nfs4-state-render` pipeline reproducible from a fresh
clone without that untracked dump, this directory carries the same 220 PNGs
(1.6 MB, user-authorized game-derived test evidence, 2026-12-26).

Engine lookup order:
1. `NFS4_RETAIL_HUD_TEX`
2. `<dir containing gold_state>/shared/pairfinal_journal_textures`
3. `build/recon/extracted/pairfinal_phase1/journal/textures`
4. repo-root `gold_state/shared/pairfinal_journal_textures`

Regenerate source copy: `nfs4-tools journal_extract build/rdc/pairfinal.full.bin
--out-dir build/recon/extracted/pairfinal_phase1/journal`.
