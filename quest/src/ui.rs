//! Everything that prints to the terminal.

use std::io::Write;

use colored::Colorize;

use crate::catalog::{Catalog, Exercise, NOT_DONE_MARKER};
use crate::progress::{self, Progress, Reward};

pub fn init() {
    // Older Windows consoles need to be told to understand ANSI colour codes.
    #[cfg(windows)]
    {
        let _ = colored::control::set_virtual_terminal(true);
    }
}

pub fn clear() {
    print!("\x1B[2J\x1B[3J\x1B[H");
    let _ = std::io::stdout().flush();
}

pub fn print_lines(lines: &[String]) {
    for line in lines {
        println!("{line}");
    }
}

pub fn bar(done: u32, total: u32, width: usize) -> String {
    let filled = if total == 0 {
        width
    } else {
        (f64::from(done) / f64::from(total) * width as f64).round() as usize
    };
    let filled = filled.min(width);
    format!("{}{}", "█".repeat(filled), "░".repeat(width - filled))
}

pub fn progress_header(catalog: &Catalog, progress: &Progress) {
    let xp = progress.total_xp();
    let level = progress::level_for(xp, catalog.max_xp());
    let solved = solved_count(catalog, progress);
    println!(
        "{}  {}  {}  {}",
        "🦀 Rust Quest".bold(),
        format!("Lv {} · {}", level.number, level.title)
            .cyan()
            .bold(),
        format!("{xp} XP").yellow().bold(),
        format!("{solved}/{} solved", catalog.exercises.len()).dimmed(),
    );
    match level.next_xp {
        Some(next) => println!(
            "   {}  {} XP to level {}",
            bar(xp - level.min_xp, next - level.min_xp, 30).green(),
            next - xp,
            level.number + 1
        ),
        None => println!("   {}  max level reached", bar(1, 1, 30).green()),
    }
    println!(
        "   🔥 {}-day streak   👹 {}/{} bosses defeated",
        progress.current_streak(progress::today()),
        progress.bosses_defeated(catalog),
        catalog.boss_count(),
    );
    println!();
}

pub fn exercise_header(catalog: &Catalog, progress: &Progress, exercise: &Exercise, path: &str) {
    let boss = if exercise.boss {
        format!("  {}", "👹 BOSS".red().bold())
    } else {
        String::new()
    };
    let xp = if progress.hinted.contains(&exercise.name) {
        format!("+{} XP (hint used)", exercise.xp / 2)
    } else {
        format!("+{} XP", exercise.xp)
    };
    println!(
        "{} {} · {}{}  {}",
        "▶".cyan().bold(),
        exercise.name.bold(),
        exercise.title,
        boss,
        xp.yellow()
    );
    if let Some(chapter) = catalog.chapter(&exercise.chapter) {
        println!(
            "  {}",
            format!("{} · C# you know: {}", chapter.title, chapter.csharp).dimmed()
        );
    }
    println!("  {} {}", "Edit:".dimmed(), path.underline());
    println!();
}

pub fn ready_to_move_on() {
    println!("{}", "✔ It compiles and every test passes!".green().bold());
    println!(
        "  Delete the line {} to claim your XP and move on.",
        NOT_DONE_MARKER.yellow()
    );
    println!();
}

pub fn watch_help() {
    println!(
        "{}",
        "Watching. Save the file to re-check  ·  h⏎ hint  ·  s⏎ status  ·  l⏎ list  ·  q⏎ quit"
            .dimmed()
    );
}

pub fn hint(exercise: &Exercise, first_time: bool) {
    println!();
    println!("{} {}", "💡 Hint for".yellow().bold(), exercise.name.bold());
    if first_time {
        println!(
            "{}",
            format!(
                "   (this exercise is now worth {} XP instead of {})",
                exercise.xp / 2,
                exercise.xp
            )
            .dimmed()
        );
    }
    for line in exercise.hint.trim().lines() {
        println!("   {line}");
    }
    println!();
}

pub fn reward_lines(rewards: &[Reward]) -> Vec<String> {
    rewards
        .iter()
        .map(|reward| match reward {
            Reward::Xp {
                exercise,
                amount,
                hinted,
            } => {
                let note = if *hinted { " (hint used: half XP)" } else { "" };
                format!(
                    "{} {} solved  {}{}",
                    "✔".green().bold(),
                    exercise.bold(),
                    format!("+{amount} XP").yellow().bold(),
                    note.dimmed()
                )
            }
            Reward::ChapterCleared { title, bonus } => format!(
                "🏁 Chapter cleared: {}  {}",
                title.bold(),
                format!("+{bonus} XP bonus").yellow().bold()
            ),
            Reward::Badge { name, description } => {
                format!("🏅 New badge: {} · {}", name.magenta().bold(), description)
            }
            Reward::LevelUp { level, title } => format!(
                "⭐ {} You are now level {level}: {}",
                "LEVEL UP!".yellow().bold(),
                title.cyan().bold()
            ),
            Reward::Bonus { what, amount } => format!(
                "🎯 {what}  {}",
                format!("+{amount} XP bonus").yellow().bold()
            ),
        })
        .collect()
}

pub fn status(catalog: &Catalog, progress: &Progress) {
    println!();
    progress_header(catalog, progress);
    for chapter in &catalog.chapters {
        let exercises = catalog.exercises_in(&chapter.id);
        let done = exercises
            .iter()
            .filter(|e| progress.is_completed(&e.name))
            .count();
        let badge = if progress.badges.contains(&chapter.badge) {
            format!("🏅 {}", chapter.badge).magenta().to_string()
        } else {
            String::new()
        };
        println!(
            "  {:<24} {} {done}/{}  {badge}",
            chapter.title,
            bar(done as u32, exercises.len() as u32, 12).green(),
            exercises.len(),
        );
    }
    let other_badges: Vec<&str> = progress
        .badges
        .iter()
        .filter(|b| catalog.chapters.iter().all(|c| c.badge != **b))
        .map(String::as_str)
        .collect();
    if !other_badges.is_empty() {
        println!();
        println!(
            "  {} {}",
            "Badges:".bold(),
            other_badges.join(" · ").magenta()
        );
    }
    println!();
}

pub fn list(catalog: &Catalog, progress: &Progress) {
    let next = progress.next_exercise(catalog).map(|e| e.name.as_str());
    println!();
    for chapter in &catalog.chapters {
        println!(
            "{}  {}",
            chapter.title.bold(),
            format!("C#: {}", chapter.csharp).dimmed()
        );
        for exercise in catalog.exercises_in(&chapter.id) {
            let icon = if progress.is_completed(&exercise.name) {
                "✔".green()
            } else if next == Some(exercise.name.as_str()) {
                "▶".cyan()
            } else {
                "·".dimmed()
            };
            let boss = if exercise.boss { "👹" } else { "  " };
            println!(
                "  {icon} {boss} {:<14} {:<34} {}",
                exercise.name,
                exercise.title,
                format!("{} XP", exercise.xp).yellow()
            );
        }
        println!();
    }
}

fn solved_count(catalog: &Catalog, progress: &Progress) -> usize {
    catalog
        .exercises
        .iter()
        .filter(|e| progress.is_completed(&e.name))
        .count()
}

/// A plain-text stats card to paste into the team chat.
pub fn card(catalog: &Catalog, progress: &Progress) -> String {
    let xp = progress.total_xp();
    let level = progress::level_for(xp, catalog.max_xp());
    let name = progress.player.as_deref().unwrap_or("Anonymous Rustacean");
    let mut lines = vec![
        format!("🦀 Rust Quest · {name}"),
        format!("⭐ Level {} · {} · {xp} XP", level.number, level.title),
        format!(
            "📚 {}/{} exercises · 👹 {}/{} bosses · 🔥 best streak {} day(s)",
            solved_count(catalog, progress),
            catalog.exercises.len(),
            progress.bosses_defeated(catalog),
            catalog.boss_count(),
            progress.best_streak()
        ),
    ];
    if !progress.badges.is_empty() {
        let badges: Vec<&str> = progress.badges.iter().map(String::as_str).collect();
        lines.push(format!("🏅 {}", badges.join(" · ")));
    }
    lines.join("\n")
}

pub fn victory(catalog: &Catalog, progress: &Progress) {
    let crab = r"
         _~^~^~_
     \) /  o o  \ (/
       '_   ⌣   _'
       / '-----' \
";
    println!("{}", crab.red().bold());
    println!(
        "{}",
        "You finished every exercise. Welcome to Rust, Rustacean!"
            .green()
            .bold()
    );
    println!();
    println!("{}", card(catalog, progress));
    println!();
    println!("Share the card above with your team, then consider adding an exercise:");
    println!("see CONTRIBUTING.md. The best way to learn is to teach.");
}

pub fn help() {
    println!(
        "{}",
        "🦀 Rust Quest: Rust for .NET developers, one broken program at a time".bold()
    );
    println!();
    println!("Usage: cargo quest [command]");
    println!();
    let commands = [
        (
            "(none) | ui",
            "Open the game in your browser (`ui --no-open` to skip opening it)",
        ),
        (
            "watch",
            "Play in the terminal instead; re-checks every time you save",
        ),
        ("verify", "Check all remaining exercises in order, once"),
        ("hint [exercise]", "Show a hint (halves that exercise's XP)"),
        ("status", "Your level, XP, streak, bosses and badges"),
        ("list", "All chapters and exercises"),
        ("run <exercise>", "Check one exercise (also out of order)"),
        (
            "reset <exercise>",
            "Restore an exercise to its original broken state (uses git)",
        ),
        ("name <your name>", "Set the name shown on your card"),
        ("card", "Print a stats card to share with your team"),
        (
            "dev verify",
            "Maintainers: every exercise fails, every solution passes",
        ),
    ];
    for (command, description) in commands {
        println!("  {}  {description}", format!("{command:<18}").cyan());
    }
}

/// Prints the plain-English reading of a failed check below cargo's output.
pub fn explain(output: &str) {
    use crate::diagnose::{Diagnosis, diagnose};
    let Some(diagnosis) = diagnose(output) else {
        return;
    };
    println!("{}", "🧭 What's wrong, in plain English".cyan().bold());
    match diagnosis {
        Diagnosis::CompileError {
            code,
            message,
            line,
            help,
            suggestion,
            explanation,
            error_count,
            ..
        } => {
            let at = line.map_or(String::new(), |l| format!("Line {l}: "));
            let code = code.map_or(String::new(), |c| format!("  ({c})"));
            println!("   {}{}{}", at.bold(), message, code.dimmed());
            if let Some(help) = help {
                match suggestion {
                    Some(fix) => {
                        println!("   {} {help}  →  {}", "Rust suggests:".green(), fix.green())
                    }
                    None => println!("   {} {help}", "Rust suggests:".green()),
                }
            }
            println!("   {explanation}");
            if error_count > 1 {
                println!(
                    "   {}",
                    format!(
                        "This is the first of {error_count} errors. Fix it, save, and look again."
                    )
                    .dimmed()
                );
            }
        }
        Diagnosis::TestFailure {
            test, left, right, ..
        } => {
            let test = test.map_or(String::new(), |t| format!(" `{t}`"));
            println!("   It compiles, but the test{test} fails.");
            if let (Some(left), Some(right)) = (left, right) {
                println!("   Your code returned: {}", left.red());
                println!("   The test expected:  {}", right.green());
            }
            println!(
                "   Change the code so it gives the expected answer. The tests are at the bottom of the file."
            );
        }
        Diagnosis::Todo { .. } => {
            println!(
                "   The code still contains `todo!()`: a placeholder that crashes on purpose."
            );
            println!(
                "   Replace it with your own implementation (the comments explain what it should do)."
            );
        }
    }
    println!();
}
