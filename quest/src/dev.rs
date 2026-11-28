//! `cargo quest dev verify`: the maintainer check that CI runs on every PR.
//!
//! For every exercise in `info.toml` it checks that:
//! - both `exercises/Cargo.toml` and `solutions/Cargo.toml` register it as a `[[bin]]`,
//! - the exercise contains the NOT DONE marker and the solution doesn't,
//! - the reference solution passes its tests,
//! - the exercise as shipped fails (a compile error or a failing test).
//!
//! And for every warm-up, against the real compiler:
//! - predict: the option marked as the answer is exactly what the snippet does,
//! - arrange: the solution order runs, and the shuffled starting order doesn't,
//! - hypothesis: the shipped exercise really fails with the expected error code.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use colored::Colorize;

use crate::catalog::{Catalog, Warmup, WarmupKind};
use crate::warmup::{self, Arrangement};
use crate::{EXERCISES_DIR, SOLUTIONS_DIR, diagnose, progress, runner};

pub fn verify(root: &Path) -> crate::Result<ExitCode> {
    let catalog = Catalog::load(root)?;
    let mut problems: Vec<String> = Vec::new();
    let mut shipped_output: BTreeMap<String, String> = BTreeMap::new();

    // Every package ("exercises", "exercises-ext", ...) must register exactly its own exercises.
    let dirs: Vec<(String, &str)> = [EXERCISES_DIR, SOLUTIONS_DIR]
        .into_iter()
        .flat_map(|base| {
            catalog
                .crate_dirs(base)
                .into_iter()
                .map(move |dir| (dir, base))
        })
        .collect();
    for (dir, base) in &dirs {
        let bins = bin_targets(&root.join(dir).join("Cargo.toml"))?;
        let mine = catalog
            .exercises
            .iter()
            .filter(|e| e.crate_dir(base) == *dir);
        for exercise in mine {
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
            if catalog.find(name).is_none_or(|e| e.crate_dir(base) != *dir) {
                problems.push(format!(
                    "{dir}/Cargo.toml has a [[bin]] `{name}` that isn't an exercise of this package in info.toml"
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
        shipped_output.insert(exercise.name.clone(), diagnose::strip_ansi(&shipped.output));
    }

    let mut warmups = 0;
    for (exercise, index, warmup) in catalog.warmups() {
        warmups += 1;
        let label = format!("{} warm-up {index}", exercise.name);
        let seed = progress::warmup_key(&exercise.name, index);
        let problem = check_warmup(
            root,
            warmup,
            shipped_output.get(&exercise.name),
            &label,
            &seed,
        )?;
        let icon = if problem.is_none() {
            "✔".green()
        } else {
            "✘".red()
        };
        println!("{icon} {label}");
        problems.extend(problem);
    }

    println!();
    if problems.is_empty() {
        println!(
            "{} all {} exercises and {warmups} warm-ups verified",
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

/// Checks a warm-up against the real compiler. Returns a problem, if any.
fn check_warmup(
    root: &Path,
    warmup: &Warmup,
    shipped_output: Option<&String>,
    label: &str,
    seed: &str,
) -> crate::Result<Option<String>> {
    let read = |snippet: &Option<String>| -> crate::Result<String> {
        let snippet = snippet.as_deref().ok_or("missing snippet")?;
        fs::read_to_string(root.join(snippet)).map_err(|e| format!("{snippet}: {e}").into())
    };
    Ok(match warmup.kind {
        WarmupKind::Predict => {
            let actual = warmup::outcome(root, &read(&warmup.snippet)?)?;
            let marked = &warmup.options[warmup.answer];
            (actual != *marked).then(|| {
                format!("{label}: the marked answer is {marked:?}, but Rust says {actual:?}")
            })
        }
        WarmupKind::Arrange => match Arrangement::parse(&read(&warmup.snippet)?) {
            None => Some(format!("{label}: the snippet has no arrange markers")),
            Some(arrangement) => {
                let n = arrangement.lines.len();
                let solved =
                    warmup::outcome(root, &arrangement.assemble(&(0..n).collect::<Vec<_>>()))?;
                // The order players start from must not already be a solution.
                let shuffled = warmup::outcome(
                    root,
                    &arrangement.assemble(&warmup::shuffled_order(n, seed)),
                )?;
                if !solved.starts_with("Prints:") {
                    Some(format!(
                        "{label}: the solution order doesn't run: {solved:?}"
                    ))
                } else if shuffled == solved {
                    Some(format!(
                        "{label}: the shuffled starting order already works"
                    ))
                } else if !warmup
                    .prompt
                    .contains(solved.trim_start_matches("Prints:\n"))
                {
                    Some(format!(
                        "{label}: the prompt should quote the real output {:?}",
                        solved.trim_start_matches("Prints:\n")
                    ))
                } else {
                    None
                }
            }
        },
        WarmupKind::Hypothesis => {
            let code = warmup.expect_error.as_deref().unwrap_or_default();
            match shipped_output {
                Some(output) if output.contains(&format!("error[{code}]")) => None,
                _ => Some(format!(
                    "{label}: the exercise doesn't actually fail with {code}"
                )),
            }
        }
    })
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
