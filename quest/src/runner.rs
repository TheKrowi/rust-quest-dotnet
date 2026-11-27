//! Compiles and tests one exercise by shelling out to `cargo test`.

use std::ffi::OsString;
use std::fs;
use std::hash::{DefaultHasher, Hasher};
use std::path::Path;
use std::process::Command;

use crate::catalog::{Exercise, NOT_DONE_MARKER};

pub struct RunResult {
    pub passed: bool,
    /// Compiler errors and test output, with colours.
    pub output: String,
}

/// Runs `cargo test --bin <exercise>` in the `exercises` or `solutions` package.
pub fn run(root: &Path, crate_dir: &str, exercise: &Exercise) -> crate::Result<RunResult> {
    // When started through `cargo quest`, $CARGO points at the cargo that launched us.
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| OsString::from("cargo"));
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
