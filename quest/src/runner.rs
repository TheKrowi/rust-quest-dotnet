//! Compiles and tests one exercise by shelling out to `cargo test`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use crate::catalog::{Exercise, NOT_DONE_MARKER};

pub struct RunResult {
    pub passed: bool,
    /// Compiler errors and test output, with colours.
    pub output: String,
}

/// Content hashes of the files we've compiled, to notice stale timestamps.
static SEEN: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());

/// Cargo decides what to rebuild by modification time. If a file's content is
/// new to us but its timestamp is old (copied with its original timestamp,
/// synced, restored from a backup), cargo could re-run a previous build of
/// different code. In that case only, clear cargo's build cache for the package,
/// so the next build is guaranteed to be fresh. Your source files are never touched.
fn ensure_fresh_build(cargo: &OsString, manifest: &Path, package: &str, path: &Path) {
    let Some(hash) = fingerprint(path) else {
        return;
    };
    let previous = SEEN
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .insert(path.to_path_buf(), hash);
    let stale = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > Duration::from_secs(5));
    let new_content = previous != Some(hash);
    if new_content && stale {
        let _ = Command::new(cargo)
            .args(["clean", "--quiet", "--manifest-path"])
            .arg(manifest)
            .args(["--package", package])
            .output();
    }
}

/// Runs `cargo test --bin <exercise>` in the `exercises` or `solutions` package.
pub fn run(root: &Path, crate_dir: &str, exercise: &Exercise) -> crate::Result<RunResult> {
    // When started through `cargo quest`, $CARGO points at the cargo that launched us.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    ensure_fresh_build(
        &cargo,
        &root.join(crate_dir).join("Cargo.toml"),
        crate_dir,
        &exercise.path(root, crate_dir),
    );
    let manifest = root.join(crate_dir).join("Cargo.toml");
    let output = Command::new(cargo)
        .args(["test", "--quiet", "--color", "always", "--manifest-path"])
        .arg(&manifest)
        .args(["--bin", exercise.name.as_str(), "--", "--color", "always"])
        .current_dir(root)
        .output()
        .map_err(|e| {
            format!("could not start cargo ({e}). Is Rust installed? See https://rustup.rs")
        })?;

    let mut text = String::from_utf8_lossy(&output.stderr).into_owned();
    text.push_str(&String::from_utf8_lossy(&output.stdout));
    Ok(RunResult {
        passed: output.status.success(),
        output: text,
    })
}

pub fn has_marker(path: &Path) -> crate::Result<bool> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    Ok(text.lines().any(|line| line.trim() == NOT_DONE_MARKER))
}

/// A hash of the file's contents. Unlike the modification time, it changes
/// whenever the content does, even when a file is copied over with an old timestamp.
pub fn fingerprint(path: &Path) -> Option<u64> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = DefaultHasher::new();
    hasher.write(&bytes);
    Some(hasher.finish())
}
