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
}

impl Catalog {
    pub fn load(root: &Path) -> crate::Result<Catalog> {
        let path = root.join(crate::EXERCISES_DIR).join("info.toml");
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let catalog: Catalog =
            toml::from_str(&text).map_err(|e| format!("{} is invalid: {e}", path.display()))?;
        catalog.validate()?;
        Ok(catalog)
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
        }
        Ok(())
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
    /// `crate_dir` is `exercises` or `solutions`.
    pub fn path(&self, root: &Path, crate_dir: &str) -> PathBuf {
        root.join(crate_dir)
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
