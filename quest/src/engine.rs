//! The game engine behind the browser UI.
//!
//! One `Game` lives behind an `Arc<Mutex<_>>`. The web server reads snapshots
//! of it and applies the player's actions; a background checker thread watches
//! the focused exercise and re-runs `cargo test` whenever the file changes.
//! The lock is never held while cargo runs, so the UI stays responsive.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use serde::Serialize;

use crate::catalog::{Catalog, Exercise, NOT_DONE_MARKER};
use crate::diagnose::{self, Diagnosis};
use crate::progress::{self, GLOBAL_BADGES, LEVELS, Progress, Reward};
use crate::{EXERCISES_DIR, runner};

pub type Shared = Arc<Mutex<Game>>;

/// How many recent events a snapshot carries (the UI only needs new ones).
const EVENT_WINDOW: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Idle,
    Running,
    Failed,
    PassedButMarked,
    Solved,
}

/// A reward with a sequence number, so the UI celebrates each one exactly once.
#[derive(Debug, Clone, Serialize)]
pub struct Event {
    pub id: u64,
    #[serde(flatten)]
    pub reward: Reward,
}

pub struct Game {
    root: PathBuf,
    catalog: Catalog,
    progress: Progress,
    focus: String,
    status: Status,
    output: String,
    events: Vec<Event>,
    next_event_id: u64,
    version: u64,
    /// The (exercise, file contents hash) that `status` describes.
    checked: Option<(String, Option<u64>)>,
    recheck: bool,
}

/// What the checker thread needs to run one check without holding the lock.
struct Job {
    key: (String, Option<u64>),
    exercise: Exercise,
    path: PathBuf,
}

impl Game {
    pub fn new(root: &Path) -> crate::Result<Game> {
        let catalog = Catalog::load(root)?;
        let progress = Progress::load(root)?;
        let focus = progress
            .next_exercise(&catalog)
            .or(catalog.exercises.last())
            .map(|e| e.name.clone())
            .ok_or("the catalogue has no exercises")?;
        Ok(Game {
            root: root.to_path_buf(),
            catalog,
            progress,
            focus,
            status: Status::Idle,
            output: String::new(),
            events: Vec::new(),
            next_event_id: 1,
            version: 1,
            checked: None,
            recheck: false,
        })
    }

    fn bump(&mut self) {
        self.version += 1;
    }

    fn focused(&self) -> &Exercise {
        self.catalog
            .find(&self.focus)
            .expect("focus always names a catalogue exercise")
    }

    /// Solved exercises and the current one can be opened; later ones are locked.
    fn is_unlocked(&self, name: &str) -> bool {
        self.progress.is_completed(name)
            || self
                .progress
                .next_exercise(&self.catalog)
                .map(|e| e.name.as_str())
                == Some(name)
    }

    pub fn set_focus(&mut self, name: &str) -> Result<(), String> {
        if self.catalog.find(name).is_none() {
            return Err(format!("no exercise called `{name}`"));
        }
        if !self.is_unlocked(name) {
            return Err("finish the earlier exercises first".to_string());
        }
        if self.focus != name {
            self.focus = name.to_string();
            self.status = Status::Idle;
            self.output.clear();
            self.checked = None;
            self.bump();
        }
        Ok(())
    }

    pub fn request_check(&mut self) {
        self.recheck = true;
    }

    /// Reveals the hint for an exercise (halving its XP if it isn't solved yet).
    pub fn hint(&mut self, name: &str) -> Result<String, String> {
        let hint = self
            .catalog
            .find(name)
            .map(|e| e.hint.trim().to_string())
            .ok_or_else(|| format!("no exercise called `{name}`"))?;
        if self.progress.record_hint(name) {
            self.progress.save(&self.root).map_err(|e| e.to_string())?;
            self.bump();
        }
        Ok(hint)
    }

    pub fn set_name(&mut self, name: &str) -> Result<(), String> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 40 {
            return Err("pick a name of 1 to 40 characters".to_string());
        }
        self.progress.player = Some(name.to_string());
        self.progress.save(&self.root).map_err(|e| e.to_string())?;
        self.bump();
        Ok(())
    }

    /// Called by the checker with the lock held: does the focus need a (re)check?
    fn next_job(&mut self) -> Option<Job> {
        let exercise = self.focused().clone();
        let path = exercise.path(&self.root, EXERCISES_DIR);
        let key = (exercise.name.clone(), runner::fingerprint(&path));
        if !self.recheck && self.checked.as_ref() == Some(&key) {
            return None;
        }
        self.recheck = false;
        self.checked = Some(key.clone());
        self.status = Status::Running;
        self.bump();
        Some(Job {
            key,
            exercise,
            path,
        })
    }

    /// Called by the checker with the lock held, after cargo has finished.
    fn finish_job(
        &mut self,
        job: &Job,
        passed: crate::Result<runner::RunResult>,
        marked: crate::Result<bool>,
    ) {
        if self.checked.as_ref() != Some(&job.key) {
            return; // the player switched exercises meanwhile: this result is stale
        }
        self.output.clear();
        match (passed, marked) {
            (Err(error), _) | (_, Err(error)) => {
                self.status = Status::Failed;
                self.output = error.to_string();
            }
            (Ok(run), _) if !run.passed => {
                self.status = Status::Failed;
                self.output = run.output;
            }
            (Ok(_), Ok(true)) => self.status = Status::PassedButMarked,
            (Ok(_), Ok(false)) => {
                self.status = Status::Solved;
                let rewards =
                    self.progress
                        .complete(&self.catalog, &job.exercise, progress::today());
                if !rewards.is_empty() {
                    if let Err(error) = self.progress.save(&self.root) {
                        self.output = format!("could not save progress: {error}");
                    }
                    for reward in rewards {
                        self.events.push(Event {
                            id: self.next_event_id,
                            reward,
                        });
                        self.next_event_id += 1;
                    }
                    // Move on to the next exercise, like the terminal version does.
                    let next = self
                        .progress
                        .next_exercise(&self.catalog)
                        .map(|e| e.name.clone());
                    if let Some(next) = next {
                        self.focus = next;
                        self.checked = None;
                    }
                }
            }
        }
        self.bump();
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn snapshot(&self) -> Snapshot {
        let xp = self.progress.total_xp();
        let level = progress::level_for(xp, self.catalog.max_xp());
        let current = self
            .progress
            .next_exercise(&self.catalog)
            .map(|e| e.name.clone());

        let chapters = self
            .catalog
            .chapters
            .iter()
            .map(|chapter| {
                let exercises: Vec<ExerciseView> = self
                    .catalog
                    .exercises_in(&chapter.id)
                    .into_iter()
                    .map(|e| ExerciseView {
                        name: e.name.clone(),
                        title: e.title.clone(),
                        xp: e.xp,
                        boss: e.boss,
                        state: if self.progress.is_completed(&e.name) {
                            "done"
                        } else if current.as_deref() == Some(e.name.as_str()) {
                            "current"
                        } else {
                            "locked"
                        },
                        hinted: self.progress.hinted.contains(&e.name),
                        focused: e.name == self.focus,
                    })
                    .collect();
                ChapterView {
                    id: chapter.id.clone(),
                    title: chapter.title.clone(),
                    csharp: chapter.csharp.clone(),
                    badge: chapter.badge.clone(),
                    badge_earned: self.progress.badges.contains(&chapter.badge),
                    done: exercises.iter().filter(|e| e.state == "done").count(),
                    total: exercises.len(),
                    exercises,
                }
            })
            .collect();

        let mut badges: Vec<BadgeView> = self
            .catalog
            .chapters
            .iter()
            .map(|c| BadgeView {
                name: c.badge.clone(),
                description: format!("Clear the chapter \"{}\"", c.title),
                earned: self.progress.badges.contains(&c.badge),
            })
            .collect();
        badges.extend(GLOBAL_BADGES.iter().map(|(name, description)| BadgeView {
            name: (*name).to_string(),
            description: (*description).to_string(),
            earned: self.progress.badges.contains(*name),
        }));

        let start = self.events.len().saturating_sub(EVENT_WINDOW);
        Snapshot {
            version: self.version,
            player: self.progress.player.clone(),
            xp,
            level: LevelView {
                number: level.number,
                title: level.title,
                min_xp: level.min_xp,
                next_xp: level.next_xp,
                count: LEVELS.len(),
            },
            streak: self.progress.current_streak(progress::today()),
            best_streak: self.progress.best_streak(),
            bosses_defeated: self.progress.bosses_defeated(&self.catalog),
            boss_count: self.catalog.boss_count(),
            solved: self
                .catalog
                .exercises
                .iter()
                .filter(|e| self.progress.is_completed(&e.name))
                .count(),
            total: self.catalog.exercises.len(),
            badges,
            chapters,
            focus: self.focus_view(),
            events: self.events[start..].to_vec(),
            last_event_id: self.next_event_id - 1,
            card: crate::ui::card(&self.catalog, &self.progress),
            project_url: vscode_folder_url(&self.root),
        }
    }

    fn focus_view(&self) -> FocusView {
        let exercise = self.focused();
        let path = exercise.path(&self.root, EXERCISES_DIR);
        let source = fs::read_to_string(&path).unwrap_or_default();
        let marker_line = source
            .lines()
            .position(|l| l.trim() == NOT_DONE_MARKER)
            .map_or(1, |i| i + 1);
        let hinted = self.progress.hinted.contains(&exercise.name);
        let solved = self.progress.is_completed(&exercise.name);
        let chapter = self.catalog.chapter(&exercise.chapter);
        let diagnosis = (self.status == Status::Failed)
            .then(|| diagnose::diagnose(&self.output))
            .flatten();
        let problem_line = match &diagnosis {
            Some(Diagnosis::CompileError { line, .. })
            | Some(Diagnosis::TestFailure { line, .. })
            | Some(Diagnosis::Todo { line }) => *line,
            None => None,
        };
        FocusView {
            diagnosis,
            problem_url: problem_line.map(|line| vscode_url(&path, line)),
            name: exercise.name.clone(),
            title: exercise.title.clone(),
            chapter_title: chapter.map(|c| c.title.clone()).unwrap_or_default(),
            csharp: chapter.map(|c| c.csharp.clone()).unwrap_or_default(),
            boss: exercise.boss,
            xp: if hinted { exercise.xp / 2 } else { exercise.xp },
            base_xp: exercise.xp,
            hinted,
            hint: (hinted || solved).then(|| exercise.hint.trim().to_string()),
            solved,
            status: self.status,
            output: self.output.clone(),
            lesson: lesson(&source, &exercise.name),
            path: path
                .strip_prefix(&self.root)
                .unwrap_or(&path)
                .display()
                .to_string(),
            vscode_url: vscode_url(&path, marker_line),
        }
    }
}

/// The checker thread: forever re-check the focused exercise when it changes.
pub fn run_checker(shared: Shared) {
    loop {
        let job = shared.lock().expect("game lock").next_job();
        let Some(job) = job else {
            thread::sleep(Duration::from_millis(300));
            continue;
        };
        let root = shared.lock().expect("game lock").root.clone();
        // No lock held here: compiling can take a few seconds.
        let passed = runner::run(&root, EXERCISES_DIR, &job.exercise);
        let marked = runner::has_marker(&job.path);
        shared
            .lock()
            .expect("game lock")
            .finish_job(&job, passed, marked);
    }
}

/// The explanation at the top of an exercise: its leading `//` comment,
/// without the title line and the NOT DONE marker.
pub fn lesson(source: &str, name: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed == NOT_DONE_MARKER {
            continue;
        }
        if trimmed.starts_with("///") || trimmed.starts_with("//!") {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("//") {
            let text = rest.strip_prefix(' ').unwrap_or(rest);
            if lines.is_empty() && text.starts_with(name) {
                continue; // "basics1 · Immutable by default": the UI shows the title already
            }
            lines.push(text);
        } else if trimmed.is_empty() {
            if !lines.is_empty() {
                lines.push("");
            }
        } else {
            break;
        }
    }
    while lines.first().is_some_and(|l| l.trim().is_empty()) {
        lines.remove(0);
    }
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    lines.join("\n")
}

/// A link that opens the file in VS Code at the given line.
fn vscode_url(path: &Path, line: usize) -> String {
    format!("vscode://file/{}:{line}", encode_path(path))
}

/// A link that opens a folder as a VS Code workspace.
fn vscode_folder_url(path: &Path) -> String {
    format!("vscode://file/{}/", encode_path(path))
}

fn encode_path(path: &Path) -> String {
    let path = path.display().to_string().replace('\\', "/");
    path.trim_start_matches('/')
        .trim_end_matches('/')
        .chars()
        .map(|c| match c {
            '%' => "%25".to_string(),
            ' ' => "%20".to_string(),
            '#' => "%23".to_string(),
            '?' => "%3F".to_string(),
            c => c.to_string(),
        })
        .collect()
}

#[derive(Serialize)]
pub struct Snapshot {
    version: u64,
    player: Option<String>,
    xp: u32,
    level: LevelView,
    streak: u32,
    best_streak: u32,
    bosses_defeated: usize,
    boss_count: usize,
    solved: usize,
    total: usize,
    badges: Vec<BadgeView>,
    chapters: Vec<ChapterView>,
    focus: FocusView,
    events: Vec<Event>,
    last_event_id: u64,
    card: String,
    /// Opens the repository folder in VS Code, so rust-analyzer sees the project.
    project_url: String,
}

#[derive(Serialize)]
struct LevelView {
    number: usize,
    title: &'static str,
    min_xp: u32,
    next_xp: Option<u32>,
    count: usize,
}

#[derive(Serialize)]
struct BadgeView {
    name: String,
    description: String,
    earned: bool,
}

#[derive(Serialize)]
struct ChapterView {
    id: String,
    title: String,
    csharp: String,
    badge: String,
    badge_earned: bool,
    done: usize,
    total: usize,
    exercises: Vec<ExerciseView>,
}

#[derive(Serialize)]
struct ExerciseView {
    name: String,
    title: String,
    xp: u32,
    boss: bool,
    state: &'static str,
    hinted: bool,
    focused: bool,
}

#[derive(Serialize)]
struct FocusView {
    name: String,
    title: String,
    chapter_title: String,
    csharp: String,
    boss: bool,
    xp: u32,
    base_xp: u32,
    hinted: bool,
    hint: Option<String>,
    solved: bool,
    status: Status,
    output: String,
    lesson: String,
    path: String,
    vscode_url: String,
    /// A plain-English reading of the first problem in `output`.
    diagnosis: Option<Diagnosis>,
    /// Opens the exercise at the line of that problem.
    problem_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_strips_title_marker_and_code() {
        let source = "// basics1 · Title\n//\n// 🟦 C#  var x\n// 🦀 Rust  let x\n\n// I AM NOT DONE\n\n/// docs\npub fn f() {}\n";
        assert_eq!(lesson(source, "basics1"), "🟦 C#  var x\n🦀 Rust  let x");
    }

    #[test]
    fn vscode_urls_are_encoded() {
        let url = vscode_url(Path::new("C:\\My Repos\\quest\\a.rs"), 15);
        assert_eq!(url, "vscode://file/C:/My%20Repos/quest/a.rs:15");
    }

    #[test]
    fn snapshot_serializes_with_events() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut game = Game::new(root).unwrap();
        game.events.push(Event {
            id: 1,
            reward: Reward::Xp {
                exercise: "basics1".into(),
                amount: 10,
                hinted: false,
            },
        });
        let json = serde_json::to_value(game.snapshot()).unwrap();
        assert_eq!(json["events"][0]["kind"], "xp");
        assert_eq!(json["events"][0]["amount"], 10);
        assert_eq!(
            json["chapters"].as_array().unwrap().len(),
            game.catalog.chapters.len()
        );
        assert!(
            json["focus"]["vscode_url"]
                .as_str()
                .unwrap()
                .starts_with("vscode://file/")
        );
    }

    #[test]
    fn locked_exercises_cannot_be_focused() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut game = Game::new(root).unwrap();
        game.progress = Progress::default();
        assert!(game.set_focus("concurrency3").is_err());
        assert!(
            game.set_focus("tutorial1").is_ok(),
            "the first exercise is always open"
        );
        assert!(game.set_focus("basics1").is_err());
        assert!(game.set_focus("nope").is_err());
    }
}
