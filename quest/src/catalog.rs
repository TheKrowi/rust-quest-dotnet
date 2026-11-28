//! The exercise catalogue, loaded from `exercises/info.toml`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::progress::CHAPTER_BONUS;

/// While this line is in an exercise file, the exercise doesn't count as done,
/// even when it passes. That way you can keep experimenting.
pub const NOT_DONE_MARKER: &str = "// I AM NOT DONE";

#[derive(Debug, Clone, Deserialize)]
pub struct Catalog {
    #[serde(rename = "chapter")]
    pub chapters: Vec<Chapter>,
    #[serde(rename = "exercise")]
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Chapter {
    pub id: String,
    pub title: String,
    /// The C# concepts this chapter maps onto.
    pub csharp: String,
    /// Badge awarded for clearing the chapter.
    pub badge: String,
    /// Chapters that need external crates live in a second pair of packages:
    /// `package = "ext"` means `exercises-ext/` and `solutions-ext/`.
    #[serde(default)]
    pub package: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Exercise {
    pub name: String,
    pub chapter: String,
    pub title: String,
    pub xp: u32,
    #[serde(default)]
    pub boss: bool,
    pub hint: String,
    /// Optional bonus questions shown next to the exercise in the browser.
    #[serde(default)]
    pub warmup: Vec<Warmup>,
    /// Copied from the chapter when the catalogue loads.
    #[serde(skip)]
    pub package: Option<String>,
}

/// A short bonus question about an exercise. Every one is machine-checked by
/// `cargo quest dev verify`, so the marked answer is always what Rust really does.
#[derive(Debug, Clone, Deserialize)]
pub struct Warmup {
    pub kind: WarmupKind,
    pub prompt: String,
    /// A program under `warmups/` (predict: the code to reason about;
    /// arrange: the solution, with the lines to shuffle between markers).
    #[serde(default)]
    pub snippet: Option<String>,
    /// Predict and hypothesis: the choices. A predicted output is written as
    /// "Prints:\n<exact output>", or "It doesn't compile", or "It panics".
    #[serde(default)]
    pub options: Vec<String>,
    /// Index of the right option.
    #[serde(default)]
    pub answer: usize,
    /// Hypothesis: the error code the shipped exercise must really produce.
    #[serde(default)]
    pub expect_error: Option<String>,
    pub explanation: String,
    #[serde(default = "default_warmup_xp")]
    pub xp: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WarmupKind {
    /// What does this code do? One shot.
    Predict,
    /// Before you fix the exercise: why does it fail? One shot.
    Hypothesis,
    /// Put the shuffled lines in a working order. Any order with the right output counts.
    Arrange,
}

fn default_warmup_xp() -> u32 {
    5
}

impl Catalog {
    pub fn load(root: &Path) -> crate::Result<Catalog> {
        let path = root.join(crate::EXERCISES_DIR).join("info.toml");
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let mut catalog: Catalog =
            toml::from_str(&text).map_err(|e| format!("{} is invalid: {e}", path.display()))?;
        catalog.validate()?;
        let packages: Vec<(String, Option<String>)> = catalog
            .chapters
            .iter()
            .map(|c| (c.id.clone(), c.package.clone()))
            .collect();
        for exercise in &mut catalog.exercises {
            exercise.package = packages
                .iter()
                .find(|(id, _)| *id == exercise.chapter)
                .and_then(|(_, package)| package.clone());
        }
        Ok(catalog)
    }

    /// Every package directory in use for `base` ("exercises" or "solutions").
    pub fn crate_dirs(&self, base: &str) -> Vec<String> {
        let mut dirs: Vec<String> = self.exercises.iter().map(|e| e.crate_dir(base)).collect();
        dirs.sort();
        dirs.dedup();
        dirs
    }

    fn validate(&self) -> crate::Result<()> {
        let mut seen = BTreeSet::new();
        for exercise in &self.exercises {
            if !seen.insert(exercise.name.as_str()) {
                return Err(format!("duplicate exercise name `{}`", exercise.name).into());
            }
            if self.chapter(&exercise.chapter).is_none() {
                return Err(format!(
                    "exercise `{}` refers to unknown chapter `{}`",
                    exercise.name, exercise.chapter
                )
                .into());
            }
            for (i, warmup) in exercise.warmup.iter().enumerate() {
                let problem = match warmup.kind {
                    WarmupKind::Predict | WarmupKind::Hypothesis
                        if warmup.options.len() < 2 || warmup.answer >= warmup.options.len() =>
                    {
                        Some("needs at least 2 options and a valid answer index")
                    }
                    WarmupKind::Predict | WarmupKind::Arrange if warmup.snippet.is_none() => {
                        Some("needs a snippet")
                    }
                    WarmupKind::Hypothesis if warmup.expect_error.is_none() => {
                        Some("needs expect_error")
                    }
                    _ => None,
                };
                if let Some(problem) = problem {
                    return Err(format!("warm-up {i} of `{}` {problem}", exercise.name).into());
                }
            }
        }
        Ok(())
    }

    /// Every warm-up, with the exercise it belongs to and its index.
    pub fn warmups(&self) -> impl Iterator<Item = (&Exercise, usize, &Warmup)> {
        self.exercises
            .iter()
            .flat_map(|e| e.warmup.iter().enumerate().map(move |(i, w)| (e, i, w)))
    }

    pub fn chapter(&self, id: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }

    pub fn find(&self, name: &str) -> Option<&Exercise> {
        self.exercises.iter().find(|e| e.name == name)
    }

    pub fn exercises_in(&self, chapter_id: &str) -> Vec<&Exercise> {
        self.exercises
            .iter()
            .filter(|e| e.chapter == chapter_id)
            .collect()
    }

    pub fn boss_count(&self) -> usize {
        self.exercises.iter().filter(|e| e.boss).count()
    }

    /// Everything there is to earn, without hints.
    pub fn max_xp(&self) -> u32 {
        let exercises: u32 = self.exercises.iter().map(|e| e.xp).sum();
        exercises + self.chapters.len() as u32 * CHAPTER_BONUS
    }
}

impl Exercise {
    /// The package directory of this exercise for `base` ("exercises" or
    /// "solutions"): `exercises`, or `exercises-ext` for an ext chapter.
    pub fn crate_dir(&self, base: &str) -> String {
        match &self.package {
            Some(package) => format!("{base}-{package}"),
            None => base.to_string(),
        }
    }

    /// The exercise file. `base` is "exercises" or "solutions".
    pub fn path(&self, root: &Path, base: &str) -> PathBuf {
        root.join(self.crate_dir(base))
            .join(&self.chapter)
            .join(format!("{}.rs", self.name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_catalog_is_valid() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let catalog = Catalog::load(root).unwrap();
        assert!(!catalog.exercises.is_empty());
        for chapter in &catalog.chapters {
            let exercises = catalog.exercises_in(&chapter.id);
            assert!(!exercises.is_empty(), "chapter {} is empty", chapter.id);
            assert!(
                exercises.iter().any(|e| e.boss),
                "chapter {} has no boss",
                chapter.id
            );
        }
    }
}
