//! User-facing target/name resolution for the `nfs4-state-render` CLI.
//!
//! The shorthand `nfs4-state-render tick451` (or `451`, or
//! `gold_state/tick451`) is resolved here so it can be unit-tested without a
//! GPU, an engine binary or a 4K gold PNG.
//!
//! Search order for a tick: `<repo-root>/gold_state/tickNNN` first, then
//! `gold_state/tickNNN` under the cwd and every cwd ancestor (nearest first).
//! The ancestor fallback makes the shorthand work from a nested worktree whose
//! sibling checkout owns the generated (untracked) `gold_state/` tree.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{bail, Result};

/// Files `nfs4-state-render` needs before it can load a `gold_state/tickNNN`
/// directory (`docs/STATE_FILESYSTEM.md` §1).
pub const REQUIRED_STATE_FILES: &[&str] = &[
    "manifest.json",
    "frame.json",
    "camera.json",
    "racers.json",
    "cloud.json",
    "hud.json",
];

/// Parse a tick spec: `451`, `tick451`, `TICK640`, ... (trimmed, case-insensitive
/// on the `tick` prefix).  Anything else returns `None`.
pub fn parse_tick(spec: &str) -> Option<u64> {
    let s = spec.trim();
    let digits = match s.get(..4) {
        Some(prefix) if prefix.eq_ignore_ascii_case("tick") => &s[4..],
        _ => s,
    };
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// Canonical directory name for a tick: `tick451`.
pub fn tick_dir_name(tick: u64) -> String {
    format!("tick{tick}")
}

/// Extract `NNN` from a directory whose file name is `tickNNN`.
pub fn tick_from_dir_name(dir: &Path) -> Option<u64> {
    dir.file_name()
        .and_then(|n| n.to_str())
        .and_then(parse_tick)
}

/// Directories that may hold a generated `gold_state/` tree, in priority order:
/// the repo root, then the cwd and its ancestors (nearest first).
pub fn search_roots(repo_root: Option<&Path>, cwd: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut push = |p: &Path| {
        if !roots.iter().any(|q| q == p) {
            roots.push(p.to_path_buf());
        }
    };
    if let Some(r) = repo_root {
        push(r);
    }
    for a in cwd.ancestors() {
        push(a);
    }
    roots
}

/// Ticks that have a `gold_state/tickNNN/` directory under any search root.
pub fn gold_state_ticks(roots: &[PathBuf]) -> Vec<u64> {
    let mut ticks: Vec<u64> = Vec::new();
    for root in roots {
        let Ok(rd) = fs::read_dir(root.join("gold_state")) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                continue;
            }
            if let Some(t) = tick_from_dir_name(&path) {
                if !ticks.contains(&t) {
                    ticks.push(t);
                }
            }
        }
    }
    ticks.sort_unstable();
    ticks
}

fn available_text(roots: &[PathBuf]) -> String {
    let ticks = gold_state_ticks(roots);
    if ticks.is_empty() {
        "none found (no gold_state/tickNNN under the repo root or the cwd/ancestors)".to_string()
    } else {
        ticks
            .iter()
            .map(|t| tick_dir_name(*t))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn absolutize(cwd: &Path, p: &Path) -> PathBuf {
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cwd.join(p)
    }
}

/// Resolve the positional TARGET of `nfs4-state-render` to a state directory.
///
/// Accepted forms:
/// * `451` / `tick451` — looked up as `<root>/gold_state/tickNNN`;
/// * an existing directory — used directly (relative to the cwd);
/// * a relative/absolute path such as `gold_state/tick451` — tried relative to
///   the cwd, then the repo root, then every cwd ancestor.
pub fn resolve_state_target(spec: &str, repo_root: Option<&Path>, cwd: &Path) -> Result<PathBuf> {
    let trimmed = spec.trim();
    let as_given = Path::new(trimmed);
    if as_given.is_dir() {
        return Ok(absolutize(cwd, as_given));
    }
    if as_given.is_file() {
        bail!(
            "TARGET {} is a file, not a gold_state directory (use --out/--gold for files)",
            as_given.display()
        );
    }

    let roots = search_roots(repo_root, cwd);

    if let Some(tick) = parse_tick(trimmed) {
        let mut candidates: Vec<PathBuf> = Vec::new();
        for root in &roots {
            candidates.push(root.join("gold_state").join(tick_dir_name(tick)));
        }
        if let Some(found) = candidates.iter().find(|p| p.is_dir()) {
            return Ok(found.clone());
        }
        let looked = candidates
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(", ");
        bail!(
            "no state directory for tick {tick}.\n  \
             looked in: {looked}\n  \
             available gold_state ticks: {}\n  \
             create it with `nfs4-state-dump convert {tick}`, or pass an explicit --state-dir <DIR>",
            available_text(&roots)
        );
    }

    // A path-looking TARGET: also try it relative to the repo root and the
    // cwd ancestors so `gold_state/tick451` works from any subdirectory.
    let mut candidates: Vec<PathBuf> = vec![absolutize(cwd, as_given)];
    for root in &roots {
        let p = root.join(as_given);
        if !candidates.iter().any(|q| q == &p) {
            candidates.push(p);
        }
    }
    if let Some(found) = candidates.iter().find(|p| p.is_dir()) {
        return Ok(found.clone());
    }
    let looked = candidates
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    bail!(
        "TARGET {trimmed:?} is not a tick (451 / tick451) and no such state directory exists.\n  \
         looked in: {looked}\n  \
         available gold_state ticks: {}\n  \
         TARGET accepts 451, tick451, gold_state/tick451, or any existing tick directory path",
        available_text(&roots)
    );
}

/// Check the state directory before `StateFs::load` so a missing file or a
/// wrong directory is reported in one friendly message instead of a raw
/// `read gold_state file ...: No such file` error.
pub fn check_state_dir(dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        bail!(
            "state directory {} does not exist or is not a directory",
            dir.display()
        );
    }
    let missing: Vec<&str> = REQUIRED_STATE_FILES
        .iter()
        .copied()
        .filter(|name| !dir.join(name).is_file())
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let regen = tick_from_dir_name(dir)
        .map(|t| format!("nfs4-state-dump convert {t}"))
        .unwrap_or_else(|| "nfs4-state-dump convert <tick>".to_string());
    bail!(
        "{} is not a complete gold_state directory: missing {}.\n  \
         a tick directory contains: {}\n  \
         regenerate it with: {regen}\n  \
         (pass the tick directory itself, e.g. `nfs4-state-render tick451`, not its parent)",
        dir.display(),
        missing.join(", "),
        REQUIRED_STATE_FILES.join(", ")
    );
}

/// Default engine screenshot path for `nfs4-state-render tickNNN`:
/// `<repo-root>/build/state-render/tickNNN.png` (build/ is git-ignored).
pub fn default_out_png(repo_root: &Path, tick: u64) -> PathBuf {
    repo_root
        .join("build")
        .join("state-render")
        .join(format!("tick{tick}.png"))
}

/// Default screenshot path when the transitional R725 inputs are used: keep
/// `legacy-` in the name so it never overwrites the canonical standard output.
pub fn default_legacy_out_png(repo_root: &Path, tick: u64) -> PathBuf {
    repo_root
        .join("build")
        .join("state-render")
        .join(format!("legacy-tick{tick}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    /// A unique empty directory under the OS temp dir (cleaned up by Drop).
    struct Tmp(PathBuf);

    impl Tmp {
        fn new(tag: &str) -> Self {
            let n = NEXT.fetch_add(1, Ordering::SeqCst);
            let dir = std::env::temp_dir().join(format!(
                "nfs4_staterender_resolve_{tag}_{}_{n}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).unwrap();
            Tmp(dir)
        }

        fn mkdir(&self, rel: &str) -> PathBuf {
            let p = self.0.join(rel);
            fs::create_dir_all(&p).unwrap();
            p
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn tick_specs_accept_number_and_tick_prefix_case_insensitively() {
        assert_eq!(parse_tick("451"), Some(451));
        assert_eq!(parse_tick("tick451"), Some(451));
        assert_eq!(parse_tick("TICK640"), Some(640));
        assert_eq!(parse_tick("  tick451  "), Some(451));
        assert_eq!(parse_tick("tick"), None);
        assert_eq!(parse_tick("tick-451"), None);
        assert_eq!(parse_tick("451.0"), None);
        assert_eq!(parse_tick("451px"), None);
        assert_eq!(parse_tick(""), None);
        // Multi-byte input must not panic on slicing.
        assert_eq!(parse_tick("ééé"), None);
        assert_eq!(
            tick_from_dir_name(Path::new("gold_state/tick451")),
            Some(451)
        );
        assert_eq!(tick_from_dir_name(Path::new("gold_state/not-a-tick")), None);
    }

    #[test]
    fn tick_lookup_prefers_repo_root_then_cwd_ancestors() {
        let tmp = Tmp::new("lookup");
        let repo = tmp.mkdir("repo");
        let cwd = repo.join("build/tmp/wt");
        fs::create_dir_all(&cwd).unwrap();
        let in_repo = tmp.mkdir("repo/gold_state/tick451");
        let nested = repo.join("gold_state/tick640");
        fs::create_dir_all(&nested).unwrap();
        let cwd_tick = cwd.join("gold_state/tick451");
        fs::create_dir_all(&cwd_tick).unwrap();

        let roots = search_roots(Some(&repo), &cwd);
        assert_eq!(roots[0], repo);
        assert_eq!(gold_state_ticks(&roots), vec![451, 640]);

        // `<repo-root>/gold_state/tick451` wins over `<cwd>/gold_state/tick451`.
        let got = resolve_state_target("451", Some(&repo), &cwd).unwrap();
        assert_eq!(got, in_repo);

        // A nested worktree (no local gold_state) falls back to the ancestor.
        let wt = tmp.mkdir("repo/build/tmp/wt_plain");
        let got = resolve_state_target("tick640", Some(&wt), &wt).unwrap();
        assert_eq!(got, nested);
    }

    #[test]
    fn path_targets_resolve_relative_to_cwd_repo_and_ancestors() {
        let tmp = Tmp::new("path");
        let repo = tmp.mkdir("repo");
        let state = tmp.mkdir("repo/gold_state/tick451");
        let elsewhere = tmp.mkdir("elsewhere");

        // Existing path relative to the cwd.
        let got = resolve_state_target("gold_state/tick451", Some(&repo), &repo).unwrap();
        assert_eq!(got, state);

        // Same spec from an unrelated cwd: still found under the repo root.
        let got = resolve_state_target("gold_state/tick451", Some(&repo), &elsewhere).unwrap();
        assert_eq!(got, state);

        // An existing directory passed directly.
        let abs = state.to_string_lossy().to_string();
        let got = resolve_state_target(&abs, None, &elsewhere).unwrap();
        assert_eq!(got, state);

        // A relative directory path is joined to the cwd.
        let rel = pathdiff(&state, &tmp.0);
        let got = resolve_state_target(&rel, None, &tmp.0).unwrap();
        assert_eq!(got, state);
    }

    fn pathdiff(target: &Path, base: &Path) -> String {
        let t: Vec<_> = target.components().collect();
        let b: Vec<_> = base.components().collect();
        let common = t.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let mut parts: Vec<String> = Vec::new();
        for _ in common..b.len() {
            parts.push("..".into());
        }
        for c in &t[common..] {
            parts.push(c.as_os_str().to_string_lossy().into_owned());
        }
        parts.join("/")
    }

    #[test]
    fn missing_tick_error_lists_available_ticks_and_the_import_command() {
        let tmp = Tmp::new("missing");
        let repo = tmp.mkdir("repo");
        tmp.mkdir("repo/gold_state/tick451");
        let err = resolve_state_target("999", Some(&repo), &repo)
            .unwrap_err()
            .to_string();
        assert!(err.contains("no state directory for tick 999"), "{err}");
        assert!(err.contains("tick451"), "{err}");
        assert!(err.contains("nfs4-state-dump convert 999"), "{err}");
        assert!(err.contains("--state-dir"), "{err}");
    }

    #[test]
    fn unrelated_target_error_explains_the_accepted_forms() {
        let tmp = Tmp::new("bad");
        let repo = tmp.mkdir("repo");
        let err = resolve_state_target("banana", Some(&repo), &repo)
            .unwrap_err()
            .to_string();
        assert!(err.contains("TARGET \"banana\" is not a tick"), "{err}");
        assert!(err.contains("451, tick451, gold_state/tick451"), "{err}");
    }

    #[test]
    fn incomplete_state_dir_lists_every_missing_file_at_once() {
        let tmp = Tmp::new("incomplete");
        let dir = tmp.mkdir("gold_state/tick451");
        fs::write(dir.join("manifest.json"), b"{}").unwrap();
        let err = check_state_dir(&dir).unwrap_err().to_string();
        for missing in [
            "frame.json",
            "camera.json",
            "racers.json",
            "cloud.json",
            "hud.json",
        ] {
            assert!(err.contains(missing), "{err}");
        }
        assert!(!err.contains("missing manifest.json"), "{err}");
        assert!(err.contains("nfs4-state-dump convert 451"), "{err}");

        fs::write(dir.join("frame.json"), b"{}").unwrap();
        fs::write(dir.join("camera.json"), b"{}").unwrap();
        fs::write(dir.join("racers.json"), b"{}").unwrap();
        fs::write(dir.join("cloud.json"), b"{}").unwrap();
        fs::write(dir.join("hud.json"), b"{}").unwrap();
        assert!(check_state_dir(&dir).is_ok());
    }

    #[test]
    fn default_output_names_live_under_build_state_render() {
        let root = Path::new("/repo");
        assert_eq!(
            default_out_png(root, 451),
            root.join("build/state-render/tick451.png")
        );
        assert_eq!(
            default_legacy_out_png(root, 640),
            root.join("build/state-render/legacy-tick640.png")
        );
    }
}
