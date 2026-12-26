//! Virtual file system for the original *Need for Speed 4: High Stakes* data.
//!
//! The retail game ships its data in three layers:
//!
//! 1. Plain files on disk (`DATA/TRACKS/...`, `DATA/AUDIO/...`).
//! 2. EA `BIGF` archives (`.VIV`), a big-endian container with a flat
//!    directory of `(offset, size, name)` records.
//! 3. `QFS` compressed payloads (either a loose `.QFS` file or a member of a
//!    `VIV`). QFS is a byte-oriented LZ77 variant with a 17-bit window.
//!
//! This crate only deals with (1)-(3). Parsing of the actual asset formats
//! (FSH textures, track geometry, ...) lives in `nfs4-assets`.

pub mod qfs;
pub mod viv;

use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

pub use qfs::{decompress_qfs, is_qfs};
pub use viv::{VivArchive, VivEntry};

/// Errors produced by the virtual file system.
#[derive(Debug, thiserror::Error)]
pub enum VfsError {
    #[error("i/o error at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("not a BIGF archive: {0}")]
    NotBigf(PathBuf),
    #[error("corrupt BIGF archive {path}: {reason}")]
    BadBigf { path: PathBuf, reason: String },
    #[error("archive member not found: {0}")]
    MemberNotFound(String),
    #[error("invalid QFS stream: {0}")]
    Qfs(String),
    #[error("path escapes the game root: {0}")]
    UnsafePath(String),
}

pub type Result<T> = std::result::Result<T, VfsError>;

/// Handle to an installed copy of the game.
#[derive(Debug, Clone)]
pub struct GameData {
    root: PathBuf,
}

impl GameData {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Try to locate a game installation from a starting directory.
    ///
    /// Accepts either the directory that contains `DATA/` or a directory that
    /// contains `nfs4.exe`/`eacsnd.dll` with a `DATA/` sibling.
    pub fn auto_detect(start: impl AsRef<Path>) -> Option<Self> {
        let start = start.as_ref();
        let mut candidates = Vec::new();
        candidates.push(start.to_path_buf());
        if let Some(parent) = start.parent() {
            candidates.push(parent.to_path_buf());
        }
        for c in candidates {
            if c.join("DATA").is_dir() || c.join("data").is_dir() {
                return Some(Self::new(c));
            }
        }
        None
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve a game-relative path case-insensitively (the game was written
    /// for Windows 9x and mixes `\` and `/`, upper and lower case).
    pub fn resolve(&self, rel: &str) -> Option<PathBuf> {
        let rel = rel.replace('\\', "/");
        let mut cur = self.root.clone();
        for comp in rel.split('/') {
            if comp.is_empty() || comp == "." {
                continue;
            }
            // On Windows `C:Windows` is a drive-prefixed component: joining it
            // would replace the whole game root.  Only plain relative
            // components are allowed here.
            if !is_safe_relative(Path::new(comp)) {
                return None;
            }
            let next = cur.join(comp);
            if next.exists() {
                cur = next;
                continue;
            }
            let mut found = None;
            for entry in fs::read_dir(&cur).ok()?.flatten() {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.eq_ignore_ascii_case(comp) {
                    found = Some(entry.path());
                    break;
                }
            }
            cur = found?;
        }
        Some(cur)
    }

    pub fn read(&self, rel: &str) -> Result<Vec<u8>> {
        let path = self
            .resolve(rel)
            .ok_or_else(|| VfsError::MemberNotFound(rel.to_string()))?;
        fs::read(&path).map_err(|source| VfsError::Io { path, source })
    }

    pub fn exists(&self, rel: &str) -> bool {
        self.resolve(rel).is_some()
    }

    pub fn open_viv(&self, rel: &str) -> Result<VivArchive> {
        let path = self
            .resolve(rel)
            .ok_or_else(|| VfsError::MemberNotFound(rel.to_string()))?;
        let bytes = fs::read(&path).map_err(|source| VfsError::Io {
            path: path.clone(),
            source,
        })?;
        VivArchive::parse(bytes).map_err(|e| match e {
            VfsError::BadBigf { reason, .. } => VfsError::BadBigf {
                path: path.clone(),
                reason,
            },
            other => other,
        })
    }

    /// Read a member of a VIV, transparently decompressing QFS payloads.
    pub fn read_archive_member(&self, viv_rel: &str, member: &str) -> Result<Vec<u8>> {
        let archive = self.open_viv(viv_rel)?;
        archive.read_member(member)
    }
}

/// Normalised archive member key: forward slashes, lower case.
pub(crate) fn member_key(name: &str) -> String {
    name.replace('\\', "/").to_ascii_lowercase()
}

impl fmt::Display for GameData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GameData({})", self.root.display())
    }
}

/// Guard against absolute paths / drive letters sneaking into a resolved
/// relative path (defensive: game data is trusted, mod data might not be).
pub fn is_safe_relative(rel: &Path) -> bool {
    rel.components().all(|c| match c {
        Component::Normal(name) => safe_component(name),
        Component::CurDir => true,
        _ => false,
    })
}

/// Windows strips trailing dots/spaces and aliases reserved device names
/// during CreateFileW, so a component like `.. ` (Normal(".. ")) would escape
/// the extraction root even though Rust's lexical components look harmless.
/// Colons are rejected on every host so a Windows drive prefix such as
/// `C:/a` is never accepted just because the extracting OS is not Windows.
fn safe_component(name: &std::ffi::OsStr) -> bool {
    let Some(s) = name.to_str() else {
        return false;
    };
    if s.contains(':') {
        return false;
    }
    #[cfg(windows)]
    {
        if s.ends_with('.') || s.ends_with(' ') {
            return false;
        }
        let stem = s.split('.').next().unwrap_or(s).trim_end_matches(' ');
        let upper = stem.to_ascii_uppercase();
        if matches!(
            upper.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$" | "CLOCK$"
        ) {
            return false;
        }
        // Win32 also treats superscript 1/2/3 as COM/LPT digits.
        let normalized: String = upper
            .chars()
            .map(|c| match c {
                '¹' => '1',
                '²' => '2',
                '³' => '3',
                other => other,
            })
            .collect();
        let bytes = normalized.as_bytes();
        if bytes.len() == 4
            && (normalized.starts_with("COM") || normalized.starts_with("LPT"))
            && bytes[3].is_ascii_digit()
            && bytes[3] != b'0'
        {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn member_keys_are_normalised() {
        assert_eq!(member_key("Cars\\B911\\Car.FCE"), "cars/b911/car.fce");
    }

    #[test]
    fn safe_paths() {
        assert!(is_safe_relative(Path::new("a/b")));
        assert!(!is_safe_relative(Path::new("../a")));
        assert!(!is_safe_relative(Path::new("C:/a")));
        if cfg!(windows) {
            assert!(!is_safe_relative(Path::new("C:Windows/win.ini")));
            assert!(!is_safe_relative(Path::new(".. /pwn.bin")));
            assert!(!is_safe_relative(Path::new("dir./x")));
            assert!(!is_safe_relative(Path::new("CON")));
            assert!(!is_safe_relative(Path::new("com1.txt")));
            assert!(!is_safe_relative(Path::new("COM¹.TXT")));
            assert!(!is_safe_relative(Path::new("NUL:stream")));
            assert!(is_safe_relative(Path::new("normal/file.txt")));
        }
    }
}
