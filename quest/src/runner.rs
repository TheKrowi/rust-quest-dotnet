//! Compiles and tests one exercise by shelling out to `cargo test`.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;
use std::process::Command;
use std::sync::Mutex;
use std::time::{Duration, SystemTime};

use crate::catalog::{Exercise, NOT_DONE_MARKER};

pub struct RunResult {
    pub passed: bool,
    /// Compiler errors and test output, with colours.
    pub output: String,
}

/// Content hashes of the files we've compiled before, by path. Kept on disk in
/// `<package>/target/quest-fingerprints.json`, so it survives restarts.
static SEEN: Mutex<Option<BTreeMap<String, u64>>> = Mutex::new(None);

/// Cargo decides what to rebuild by modification time. If a file we compiled
/// before now has different content but an old timestamp (copied with its
/// original timestamp, synced, restored from a backup), cargo could re-run the
/// previous build of the old code. In that case only, clear cargo's build cache
/// for the package so the next build is fresh. Normal editor saves have a fresh
/// timestamp and never trigger this, and your source files are never touched.
fn ensure_fresh_build(cargo: &OsString, root: &Path, crate_dir: &str, path: &Path) {
    let Some(hash) = fingerprint(path) else {
        return;
    };
    let store = root
        .join(crate_dir)
        .join("target")
        .join("quest-fingerprints.json");
    let key = path.display().to_string();
    let mut guard = SEEN.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let seen = guard.get_or_insert_with(|| {
        fs::read_to_string(&store)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    });
    let previous = seen.insert(key, hash);
    if previous == Some(hash) {
        return;
    }
    let _ = fs::create_dir_all(store.parent().unwrap_or(root));
    let _ = fs::write(&store, serde_json::to_string(&*seen).unwrap_or_default());
    drop(guard);

    let stale = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|modified| SystemTime::now().duration_since(modified).ok())
        .is_some_and(|age| age > Duration::from_secs(5));
    if previous.is_some() && stale {
        let _ = Command::new(cargo)
            .args(["clean", "--quiet", "--manifest-path"])
            .arg(root.join(crate_dir).join("Cargo.toml"))
            .args(["--package", crate_dir])
            .output();
    }
}

/// Runs `cargo test --bin <exercise>` in the exercise's package. `base` is
/// "exercises" or "solutions"; ext chapters live in `exercises-ext` / `solutions-ext`.
pub fn run(root: &Path, base: &str, exercise: &Exercise) -> crate::Result<RunResult> {
    // When started through `cargo quest`, $CARGO points at the cargo that launched us.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
    let crate_dir = exercise.crate_dir(base);
    ensure_fresh_build(&cargo, root, &crate_dir, &exercise.path(root, base));
    let manifest = root.join(&crate_dir).join("Cargo.toml");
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
