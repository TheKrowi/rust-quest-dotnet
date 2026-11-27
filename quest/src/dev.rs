//! `cargo quest dev verify`: the maintainer check that CI runs on every PR.
//!
//! For every exercise in `info.toml` it checks that:
//! - both `exercises/Cargo.toml` and `solutions/Cargo.toml` register it as a `[[bin]]`,
//! - the exercise contains the NOT DONE marker and the solution doesn't,
//! - the reference solution passes its tests,
//! - the exercise as shipped fails (a compile error or a failing test).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use colored::Colorize;

use crate::catalog::Catalog;
use crate::{EXERCISES_DIR, SOLUTIONS_DIR, runner};

pub fn verify(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut problems: Vec<String> = Vec::new();

    for dir in [EXERCISES_DIR, SOLUTIONS_DIR] {
        let bins = bin_targets(&root.join(dir).join("Cargo.toml"))?;
        for exercise in &catalog.exercises {
            let expected = format!("{}/{}.rs", exercise.chapter, exercise.name);
            match bins.get(&exercise.name) {
                None => problems.push(format!(
                    "{dir}/Cargo.toml has no [[bin]] named `{}`",
                    exercise.name
                )),
                Some(path) if *path != expected => problems.push(format!(
                    "{dir}/Cargo.toml: `{}` points to `{path}`, expected `{expected}`",
                    exercise.name
                )),
                Some(_) => {}
            }
        }
        for name in bins.keys() {
            if catalog.find(name).is_none() {
                problems.push(format!(
                    "{dir}/Cargo.toml has a [[bin]] `{name}` that is missing from info.toml"
                ));
            }
        }
    }

    for exercise in &catalog.exercises {
        let exercise_path = exercise.path(root, EXERCISES_DIR);
        let solution_path = exercise.path(root, SOLUTIONS_DIR);
        if !exercise_path.exists() || !solution_path.exists() {
            problems.push(format!(
                "{}: the exercise or its solution file is missing",
                exercise.name
            ));
            println!("{} {}", "✘".red(), exercise.name);
            continue;
        }

        let mut ok = true;
        if !runner::has_marker(&exercise_path)? {
            ok = false;
            problems.push(format!(
                "{}: the exercise has no NOT DONE marker",
                exercise.name
            ));
        }
        if runner::has_marker(&solution_path)? {
            ok = false;
            problems.push(format!(
                "{}: the solution still has the NOT DONE marker",
                exercise.name
            ));
        }
        let solution = runner::run(root, SOLUTIONS_DIR, exercise)?;
        if !solution.passed {
            ok = false;
            problems.push(format!(
                "{}: the reference solution fails:\n{}",
                exercise.name, solution.output
            ));
        }
        let shipped = runner::run(root, EXERCISES_DIR, exercise)?;
        if shipped.passed {
            ok = false;
            problems.push(format!(
                "{}: the exercise passes as shipped, but it must start broken",
                exercise.name
            ));
        }
        let icon = if ok { "✔".green() } else { "✘".red() };
        println!("{icon} {}", exercise.name);
    }

    println!();
    if problems.is_empty() {
        println!(
            "{} all {} exercises verified",
            "✔".green().bold(),
            catalog.exercises.len()
        );
        Ok(ExitCode::SUCCESS)
    } else {
        for problem in &problems {
            println!("{} {problem}", "✘".red().bold());
        }
        Ok(ExitCode::FAILURE)
    }
}

/// `[[bin]]` name -> path, from a Cargo manifest.
fn bin_targets(manifest: &Path) -> crate::Result<BTreeMap<String, String>> {
    let text = fs::read_to_string(manifest)
        .map_err(|e| format!("cannot read {}: {e}", manifest.display()))?;
    let table: toml::Table = toml::from_str(&text)?;
    let mut bins = BTreeMap::new();
    if let Some(list) = table.get("bin").and_then(|b| b.as_array()) {
        for bin in list {
            let name = bin.get("name").and_then(|v| v.as_str());
            let path = bin.get("path").and_then(|v| v.as_str());
            if let (Some(name), Some(path)) = (name, path) {
                bins.insert(name.to_string(), path.replace('\\', "/"));
            }
        }
    }
    Ok(bins)
}
