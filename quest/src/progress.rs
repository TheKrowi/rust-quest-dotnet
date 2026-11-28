//! Your save game: XP, badges, streaks. Stored in `.quest-progress.json`
//! at the repository root (git-ignored, so it never ends up in a PR).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, Exercise};

pub const PROGRESS_FILE: &str = ".quest-progress.json";

/// Extra XP for clearing every exercise in a chapter.
pub const CHAPTER_BONUS: u32 = 25;

/// Badges that aren't tied to a chapter: (name, how to earn it).
pub const GLOBAL_BADGES: [(&str, &str); 5] = [
    ("Clean Hands", "Clear a whole chapter without a single hint"),
    ("Boss Slayer", "Defeat 3 boss exercises"),
    ("On Fire", "Practise 3 days in a row"),
    ("Habit Formed", "Practise 7 days in a row"),
    ("Ferris' Friend", "Finish every exercise"),
];

/// Levels are fractions of the maximum XP, so they keep working when
/// colleagues add new exercises.
pub const LEVELS: [(f64, &str); 9] = [
    (0.00, "Garbage Collected"),
    (0.04, "Hello-World Tourist"),
    (0.10, "Borrower"),
    (0.18, "Move-Semantics Mover"),
    (0.28, "Pattern Matcher"),
    (0.40, "Trait Tailor"),
    (0.53, "Iterator Alchemist"),
    (0.67, "Fearless Concurrent"),
    (0.80, "Certified Rustacean"),
];

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Progress {
    pub player: Option<String>,
    pub completed: BTreeMap<String, Completion>,
    pub hinted: BTreeSet<String>,
    pub badges: BTreeSet<String>,
    pub bonus_xp: u32,
    /// Days (since 1970-01-01, UTC) on which you completed something.
    pub active_days: BTreeSet<u64>,
    /// Answered warm-ups, keyed "exercise#index".
    pub warmups: BTreeMap<String, WarmupRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WarmupRecord {
    pub correct: bool,
    pub xp: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Completion {
    pub xp: u32,
    pub day: u64,
    pub hinted: bool,
}

/// Something worth celebrating. An enum with data: C#'s missing discriminated union.
/// Serialized for the browser UI as `{"kind": "xp", "exercise": ..., ...}`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Reward {
    Xp {
        exercise: String,
        amount: u32,
        hinted: bool,
    },
    ChapterCleared {
        title: String,
        bonus: u32,
    },
    Badge {
        name: String,
        description: String,
    },
    LevelUp {
        level: usize,
        title: &'static str,
    },
    /// Bonus XP from a warm-up question.
    Bonus {
        what: String,
        amount: u32,
    },
}

pub fn warmup_key(exercise: &str, index: usize) -> String {
    format!("{exercise}#{index}")
}

pub struct Level {
    pub number: usize,
    pub title: &'static str,
    pub min_xp: u32,
    pub next_xp: Option<u32>,
}

pub fn today() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0)
}

pub fn level_for(xp: u32, max_xp: u32) -> Level {
    let thresholds: Vec<u32> = LEVELS
        .iter()
        .map(|(fraction, _)| (fraction * f64::from(max_xp)).round() as u32)
        .collect();
    let index = thresholds.iter().rposition(|&t| xp >= t).unwrap_or(0);
    Level {
        number: index + 1,
        title: LEVELS[index].1,
        min_xp: thresholds[index],
        next_xp: thresholds.get(index + 1).copied(),
    }
}

impl Progress {
    fn path(root: &Path) -> PathBuf {
        root.join(PROGRESS_FILE)
    }

    pub fn load(root: &Path) -> crate::Result<Progress> {
        let path = Self::path(root);
        match fs::read_to_string(&path) {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(progress) => Ok(progress),
                Err(e) => Err(format!(
                    "{} is corrupt ({e}). Delete it to start over.",
                    path.display()
                )
                .into()),
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Progress::default()),
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, root: &Path) -> crate::Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        fs::write(Self::path(root), json)?;
        Ok(())
    }

    pub fn is_completed(&self, name: &str) -> bool {
        self.completed.contains_key(name)
    }

    pub fn total_xp(&self) -> u32 {
        self.completed.values().map(|c| c.xp).sum::<u32>()
            + self.bonus_xp
            + self.warmups.values().map(|w| w.xp).sum::<u32>()
    }

    /// Records a warm-up answer. Returns the rewards, or None if this warm-up
    /// was already answered (XP is only ever awarded once).
    ///
    /// Warm-up XP is a bonus on top of the course: `max_xp` (and so the level
    /// thresholds) doesn't include it, so terminal-only players aren't held back.
    pub fn record_warmup(
        &mut self,
        catalog: &Catalog,
        key: &str,
        what: &str,
        correct: bool,
        xp: u32,
        today: u64,
    ) -> Option<Vec<Reward>> {
        if self.warmups.contains_key(key) {
            return None;
        }
        let max_xp = catalog.max_xp();
        let level_before = level_for(self.total_xp(), max_xp).number;
        let amount = if correct { xp } else { 0 };
        self.warmups.insert(
            key.to_string(),
            WarmupRecord {
                correct,
                xp: amount,
            },
        );
        let mut rewards = Vec::new();
        if amount > 0 {
            self.active_days.insert(today);
            rewards.push(Reward::Bonus {
                what: what.to_string(),
                amount,
            });
            let level_after = level_for(self.total_xp(), max_xp);
            if level_after.number > level_before {
                rewards.push(Reward::LevelUp {
                    level: level_after.number,
                    title: level_after.title,
                });
            }
        }
        Some(rewards)
    }

    /// The first exercise, in course order, that isn't done yet.
    pub fn next_exercise<'a>(&self, catalog: &'a Catalog) -> Option<&'a Exercise> {
        catalog
            .exercises
            .iter()
            .find(|e| !self.is_completed(&e.name))
    }

    /// Returns true the first time a hint is taken for an unfinished exercise.
    pub fn record_hint(&mut self, name: &str) -> bool {
        if self.is_completed(name) {
            return false;
        }
        self.hinted.insert(name.to_string())
    }

    pub fn bosses_defeated(&self, catalog: &Catalog) -> usize {
        catalog
            .exercises
            .iter()
            .filter(|e| e.boss && self.is_completed(&e.name))
            .count()
    }

    /// Consecutive active days ending today (or yesterday: the streak isn't
    /// broken until a whole day passes).
    pub fn current_streak(&self, today: u64) -> u32 {
        let mut day = if self.active_days.contains(&today) {
            today
        } else if today > 0 && self.active_days.contains(&(today - 1)) {
            today - 1
        } else {
            return 0;
        };
        let mut streak = 0;
        while self.active_days.contains(&day) {
            streak += 1;
            if day == 0 {
                break;
            }
            day -= 1;
        }
        streak
    }

    pub fn best_streak(&self) -> u32 {
        let mut best = 0;
        let mut run = 0;
        let mut previous: Option<u64> = None;
        for &day in &self.active_days {
            run = if previous.is_some_and(|p| p + 1 == day) {
                run + 1
            } else {
                1
            };
            best = best.max(run);
            previous = Some(day);
        }
        best
    }

    /// Bank a finished exercise and return everything that was earned.
    pub fn complete(&mut self, catalog: &Catalog, exercise: &Exercise, today: u64) -> Vec<Reward> {
        if self.is_completed(&exercise.name) {
            return Vec::new();
        }
        let max_xp = catalog.max_xp();
        let level_before = level_for(self.total_xp(), max_xp).number;

        let hinted = self.hinted.contains(&exercise.name);
        let amount = if hinted { exercise.xp / 2 } else { exercise.xp };
        self.completed.insert(
            exercise.name.clone(),
            Completion {
                xp: amount,
                day: today,
                hinted,
            },
        );
        self.active_days.insert(today);
        let mut rewards = vec![Reward::Xp {
            exercise: exercise.name.clone(),
            amount,
            hinted,
        }];

        if let Some(chapter) = catalog.chapter(&exercise.chapter) {
            let in_chapter = catalog.exercises_in(&chapter.id);
            if in_chapter.iter().all(|e| self.is_completed(&e.name)) {
                self.bonus_xp += CHAPTER_BONUS;
                rewards.push(Reward::ChapterCleared {
                    title: chapter.title.clone(),
                    bonus: CHAPTER_BONUS,
                });
                self.award(
                    &mut rewards,
                    &chapter.badge,
                    &format!("Cleared the chapter \"{}\"", chapter.title),
                );
                if in_chapter.iter().all(|e| !self.hinted.contains(&e.name)) {
                    self.award(
                        &mut rewards,
                        "Clean Hands",
                        "Cleared a whole chapter without a single hint",
                    );
                }
            }
        }

        if self.bosses_defeated(catalog) >= 3 {
            self.award(&mut rewards, "Boss Slayer", "Defeated 3 boss exercises");
        }
        let best = self.best_streak();
        if best >= 3 {
            self.award(&mut rewards, "On Fire", "Practised 3 days in a row");
        }
        if best >= 7 {
            self.award(&mut rewards, "Habit Formed", "Practised 7 days in a row");
        }
        if catalog.exercises.iter().all(|e| self.is_completed(&e.name)) {
            self.award(&mut rewards, "Ferris' Friend", "Finished every exercise");
        }

        let level_after = level_for(self.total_xp(), max_xp);
        if level_after.number > level_before {
            rewards.push(Reward::LevelUp {
                level: level_after.number,
                title: level_after.title,
            });
        }
        rewards
    }

    fn award(&mut self, rewards: &mut Vec<Reward>, name: &str, description: &str) {
        if self.badges.insert(name.to_string()) {
            rewards.push(Reward::Badge {
                name: name.to_string(),
                description: description.to_string(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::Chapter;

    fn exercise(name: &str, xp: u32, boss: bool) -> Exercise {
        Exercise {
            name: name.to_string(),
            chapter: "c1".to_string(),
            title: name.to_uppercase(),
            xp,
            boss,
            hint: String::new(),
            warmup: Vec::new(),
            package: None,
        }
    }

    fn catalog() -> Catalog {
        Catalog {
            chapters: vec![Chapter {
                id: "c1".to_string(),
                title: "One".to_string(),
                csharp: "stuff".to_string(),
                badge: "Badge One".to_string(),
                package: None,
            }],
            exercises: vec![exercise("a", 10, false), exercise("b", 50, true)],
        }
    }

    #[test]
    fn clearing_a_chapter_awards_bonus_and_badges() {
        let catalog = catalog();
        let mut progress = Progress::default();

        let first = progress.complete(&catalog, &catalog.exercises[0], 100);
        assert_eq!(
            first[0],
            Reward::Xp {
                exercise: "a".to_string(),
                amount: 10,
                hinted: false
            }
        );

        let second = progress.complete(&catalog, &catalog.exercises[1], 100);
        assert!(second.contains(&Reward::ChapterCleared {
            title: "One".to_string(),
            bonus: CHAPTER_BONUS
        }));
        assert!(progress.badges.contains("Badge One"));
        assert!(progress.badges.contains("Clean Hands"));
        assert!(progress.badges.contains("Ferris' Friend"));
        assert_eq!(progress.total_xp(), 10 + 50 + CHAPTER_BONUS);
    }

    #[test]
    fn hints_halve_the_xp() {
        let catalog = catalog();
        let mut progress = Progress::default();
        assert!(progress.record_hint("a"));
        assert!(!progress.record_hint("a"), "only the first hint counts");
        progress.complete(&catalog, &catalog.exercises[0], 1);
        assert_eq!(progress.total_xp(), 5);
    }

    #[test]
    fn completing_twice_earns_nothing() {
        let catalog = catalog();
        let mut progress = Progress::default();
        progress.complete(&catalog, &catalog.exercises[0], 1);
        assert!(
            progress
                .complete(&catalog, &catalog.exercises[0], 2)
                .is_empty()
        );
        assert_eq!(progress.total_xp(), 10);
    }

    #[test]
    fn streaks() {
        let progress = Progress {
            active_days: BTreeSet::from([10, 11, 12, 20]),
            ..Progress::default()
        };
        assert_eq!(progress.current_streak(12), 3);
        assert_eq!(progress.current_streak(13), 3, "yesterday still counts");
        assert_eq!(progress.current_streak(14), 0);
        assert_eq!(progress.current_streak(20), 1);
        assert_eq!(progress.best_streak(), 3);
    }

    #[test]
    fn levels_scale_with_max_xp() {
        assert_eq!(level_for(0, 1000).number, 1);
        assert_eq!(level_for(799, 1000).number, 8);
        let top = level_for(1000, 1000);
        assert_eq!(top.title, "Certified Rustacean");
        assert_eq!(top.next_xp, None);
    }

    #[test]
    fn warmup_xp_is_awarded_once() {
        let catalog = catalog();
        let mut progress = Progress::default();
        let first = progress.record_warmup(&catalog, "a#0", "warm-up", true, 5, 1);
        assert_eq!(
            first.unwrap()[0],
            Reward::Bonus {
                what: "warm-up".to_string(),
                amount: 5
            }
        );
        assert!(
            progress
                .record_warmup(&catalog, "a#0", "warm-up", true, 5, 1)
                .is_none()
        );
        assert_eq!(progress.total_xp(), 5);
    }

    #[test]
    fn a_wrong_answer_locks_the_warmup_without_xp() {
        let catalog = catalog();
        let mut progress = Progress::default();
        let rewards = progress.record_warmup(&catalog, "a#1", "warm-up", false, 5, 1);
        assert_eq!(rewards, Some(Vec::new()));
        assert!(
            progress
                .record_warmup(&catalog, "a#1", "warm-up", true, 5, 1)
                .is_none()
        );
        assert_eq!(progress.total_xp(), 0);
    }

    #[test]
    fn saves_from_before_warmups_still_load() {
        // The exact shape version 0.1 wrote.
        let old = r#"{"player":"Ada","completed":{"basics1":{"xp":10,"day":20784,"hinted":false}},
            "hinted":[],"badges":[],"bonus_xp":0,"active_days":[20784]}"#;
        let progress: Progress = serde_json::from_str(old).unwrap();
        assert!(progress.warmups.is_empty());
        assert_eq!(progress.total_xp(), 10);
    }
}
