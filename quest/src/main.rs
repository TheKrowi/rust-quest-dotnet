//! Rust Quest: a gamified exercise runner for .NET developers learning Rust.
//!
//! Reading this crate is part of the course. Once you've done a few chapters,
//! you'll recognise everything in here: enums with data, `Result` and `?`,
//! traits from serde, iterators, threads, channels and `Arc<Mutex<T>>`,
//! and a small HTTP server built on nothing but `std::net`.

mod catalog;
mod commands;
mod dev;
mod diagnose;
mod engine;
mod progress;
mod runner;
mod ui;
mod warmup;
mod web;

use std::path::PathBuf;
use std::process::ExitCode;

use colored::Colorize;

/// Like `Task<T>` that may throw: any error type can be boxed into this.
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub const EXERCISES_DIR: &str = "exercises";
pub const SOLUTIONS_DIR: &str = "solutions";

fn main() -> ExitCode {
    ui::init();
    let root = repo_root();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();

    // Slice patterns: pattern matching on the shape of the argument list.
    let result = match args.as_slice() {
        [] | ["ui"] => web::serve(&root, true),
        ["ui", "--no-open"] => web::serve(&root, false),
        ["watch"] => commands::watch(&root),
        ["verify"] => commands::verify(&root),
        ["hint"] => commands::hint(&root, None),
        ["hint", exercise] => commands::hint(&root, Some(*exercise)),
        ["status"] => commands::status(&root),
        ["list"] => commands::list(&root),
        ["card"] => commands::card(&root),
        ["name", name @ ..] if !name.is_empty() => commands::set_name(&root, &name.join(" ")),
        ["run", exercise] => commands::run_one(&root, exercise),
        ["reset", exercise] => commands::reset(&root, exercise),
        ["dev", "verify"] => dev::verify(&root),
        ["help"] | ["--help"] | ["-h"] => {
            ui::help();
            Ok(ExitCode::SUCCESS)
        }
        _ => {
            ui::help();
            Ok(ExitCode::FAILURE)
        }
    };

    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("{} {error}", "error:".red().bold());
            ExitCode::FAILURE
        }
    }
}

/// The repository root, wherever you run `cargo quest` from.
fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the quest crate lives inside the repository")
        .to_path_buf()
}
