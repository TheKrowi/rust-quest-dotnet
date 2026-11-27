//! The player-facing commands.

use std::io::{self, BufRead};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::Duration;

use colored::Colorize;

use crate::catalog::{Catalog, Exercise};
use crate::progress::{self, Progress, Reward};
use crate::{EXERCISES_DIR, runner, ui};

/// What happened when we checked an exercise.
enum Attempt {
    /// It doesn't compile or a test fails. Holds cargo's output.
    Failed(String),
    /// Everything passes, but the NOT DONE marker is still in the file.
    PassedButMarked,
    /// Finished. Holds what was earned (empty if it was already done before).
    Completed(Vec<Reward>),
}

fn attempt(
    root: &Path,
    catalog: &Catalog,
    progress: &mut Progress,
    exercise: &Exercise,
) -> crate::Result<Attempt> {
    let result = runner::run(root, EXERCISES_DIR, exercise)?;
    if !result.passed {
        return Ok(Attempt::Failed(result.output));
    }
    if runner::has_marker(&exercise.path(root, EXERCISES_DIR))? {
        return Ok(Attempt::PassedButMarked);
    }
    let rewards = progress.complete(catalog, exercise, progress::today());
    progress.save(root)?;
    Ok(Attempt::Completed(rewards))
}

/// The main game loop: show the current exercise, wait for a save, re-check.
pub fn watch(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut progress = Progress::load(root)?;
    let commands = spawn_stdin_reader();
    let mut stdin_open = true;
    let mut banner: Vec<String> = Vec::new();

    loop {
        let Some(exercise) = progress.next_exercise(&catalog) else {
            ui::clear();
            ui::print_lines(&banner);
            ui::victory(&catalog, &progress);
            return Ok(ExitCode::SUCCESS);
        };
        let path = exercise.path(root, EXERCISES_DIR);
        // Taken before the run, so a save made while cargo is busy still triggers a re-check.
        let stamp = runner::fingerprint(&path);
        let outcome = attempt(root, &catalog, &mut progress, exercise)?;
        if let Attempt::Completed(rewards) = &outcome {
            // Celebrate on top of the next exercise's screen.
            banner.extend(ui::reward_lines(rewards));
            continue;
        }

        ui::clear();
        if !banner.is_empty() {
            ui::print_lines(&banner);
            println!();
            banner.clear();
        }
        ui::progress_header(&catalog, &progress);
        ui::exercise_header(&catalog, &progress, exercise, &relative(root, &path));
        match outcome {
            Attempt::Failed(output) => {
                println!("{output}");
                ui::explain(&output)
            }
            Attempt::PassedButMarked => ui::ready_to_move_on(),
            Attempt::Completed(_) => unreachable!("handled above"),
        }
        ui::watch_help();

        // Wait until the file changes or the player asks for something.
        loop {
            if stdin_open {
                match commands.recv_timeout(Duration::from_millis(250)) {
                    Ok(command) => match command.as_str() {
                        "q" | "quit" | "exit" => return Ok(ExitCode::SUCCESS),
                        "h" | "hint" => {
                            let first_time = progress.record_hint(&exercise.name);
                            progress.save(root)?;
                            ui::hint(exercise, first_time);
                        }
                        "s" | "status" => ui::status(&catalog, &progress),
                        "l" | "list" => ui::list(&catalog, &progress),
                        "" | "r" | "run" => break,
                        other => println!("{} unknown command `{other}`", "?".yellow()),
                    },
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => stdin_open = false,
                }
            } else {
                thread::sleep(Duration::from_millis(250));
            }
            if runner::fingerprint(&path) != stamp {
                // Give the editor a moment to finish writing the file.
                thread::sleep(Duration::from_millis(150));
                break;
            }
        }
    }
}

/// Reads commands from the keyboard on a background thread and sends them
/// over a channel, so the main loop can watch files at the same time.
fn spawn_stdin_reader() -> Receiver<String> {
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            if sender.send(line.trim().to_lowercase()).is_err() {
                break;
            }
        }
    });
    receiver
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn find<'a>(catalog: &'a Catalog, name: &str) -> crate::Result<&'a Exercise> {
    catalog.find(name).ok_or_else(|| {
        format!("there is no exercise called `{name}`. Try `cargo quest list`").into()
    })
}

/// Check all remaining exercises in order, once. Stops at the first unfinished one.
pub fn verify(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut progress = Progress::load(root)?;
    for exercise in &catalog.exercises {
        if progress.is_completed(&exercise.name) {
            continue;
        }
        println!("{} {}", "Checking".dimmed(), exercise.name);
        let path = relative(root, &exercise.path(root, EXERCISES_DIR));
        match attempt(root, &catalog, &mut progress, exercise)? {
            Attempt::Completed(rewards) => ui::print_lines(&ui::reward_lines(&rewards)),
            Attempt::PassedButMarked => {
                println!();
                ui::exercise_header(&catalog, &progress, exercise, &path);
                ui::ready_to_move_on();
                return Ok(ExitCode::FAILURE);
            }
            Attempt::Failed(output) => {
                println!();
                ui::exercise_header(&catalog, &progress, exercise, &path);
                {
                    println!("{output}");
                    ui::explain(&output)
                };
                return Ok(ExitCode::FAILURE);
            }
        }
    }
    ui::victory(&catalog, &progress);
    Ok(ExitCode::SUCCESS)
}

pub fn run_one(root: &Path, name: &str) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut progress = Progress::load(root)?;
    let exercise = find(&catalog, name)?;
    let path = relative(root, &exercise.path(root, EXERCISES_DIR));
    ui::exercise_header(&catalog, &progress, exercise, &path);
    match attempt(root, &catalog, &mut progress, exercise)? {
        Attempt::Completed(rewards) if rewards.is_empty() => {
            println!("{} already solved. Nice refresher!", "✔".green().bold());
            Ok(ExitCode::SUCCESS)
        }
        Attempt::Completed(rewards) => {
            ui::print_lines(&ui::reward_lines(&rewards));
            Ok(ExitCode::SUCCESS)
        }
        Attempt::PassedButMarked => {
            ui::ready_to_move_on();
            Ok(ExitCode::SUCCESS)
        }
        Attempt::Failed(output) => {
            {
                println!("{output}");
                ui::explain(&output)
            };
            Ok(ExitCode::FAILURE)
        }
    }
}

pub fn hint(root: &Path, name: Option<&str>) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut progress = Progress::load(root)?;
    let exercise = match name {
        Some(name) => Some(find(&catalog, name)?),
        None => progress.next_exercise(&catalog),
    };
    match exercise {
        Some(exercise) => {
            let first_time = progress.record_hint(&exercise.name);
            progress.save(root)?;
            ui::hint(exercise, first_time);
        }
        None => println!("Nothing left to hint: you've finished everything! 🎉"),
    }
    Ok(ExitCode::SUCCESS)
}

pub fn status(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let progress = Progress::load(root)?;
    ui::status(&catalog, &progress);
    Ok(ExitCode::SUCCESS)
}

pub fn list(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let progress = Progress::load(root)?;
    ui::list(&catalog, &progress);
    Ok(ExitCode::SUCCESS)
}

pub fn card(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let progress = Progress::load(root)?;
    if progress.player.is_none() {
        println!(
            "{}",
            "Tip: set your name first with `cargo quest name \"Your Name\"`".dimmed()
        );
        println!();
    }
    println!("{}", ui::card(&catalog, &progress));
    Ok(ExitCode::SUCCESS)
}

pub fn set_name(root: &Path, name: &str) -> crate::Result<ExitCode> {
    let mut progress = Progress::load(root)?;
    progress.player = Some(name.to_string());
    progress.save(root)?;
    println!("Hello, {}! 🦀", name.bold());
    Ok(ExitCode::SUCCESS)
}

pub fn reset(root: &Path, name: &str) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let exercise = find(&catalog, name)?;
    let path = exercise.path(root, EXERCISES_DIR);
    let status = Command::new("git")
        .arg("checkout")
        .arg("--")
        .arg(&path)
        .current_dir(root)
        .status()
        .map_err(|e| format!("could not run git: {e}"))?;
    if status.success() {
        println!(
            "{} {} is back to its original, broken state",
            "↺".cyan(),
            relative(root, &path)
        );
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::FAILURE)
    }
}
