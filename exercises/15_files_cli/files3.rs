// files3 · 👹 BOSS: The Word Counter CLI
//
// Time to build a real (small) command-line tool: count the words in a file and
// print the most frequent ones.
//
// 🟦 C#    static int Run(string[] args, TextWriter output) { ... }   // testable: pass a StringWriter
// 🦀 Rust  fn run(args: &[String], out: &mut impl Write) -> Result<(), String>
//          // main passes io::stdout(); tests pass a Vec<u8> and read what was written
//
// Write `run`:
//   1. parse the arguments with parse_args (already done, from the previous exercise)
//   2. read the file; if that fails: Err(format!("cannot read {file}: {error}"))
//   3. split into words with split_whitespace, trim punctuation from both ends
//      (trim_matches(|c: char| !c.is_alphanumeric())), skip what's left empty,
//      and lower-case the words if --ignore-case was given
//   4. count them, sort by count (most first), ties alphabetically
//   5. write the top N, one per line:  writeln!(out, "{word}: {count}")
//
// `writeln!` on a Write returns io::Result: turn its error into a String with
// .map_err(|e| e.to_string())? so it fits run's Result<(), String>.
//
// ✅ Replace the todo!() and make the tests pass. Then try it:
//    cargo run -q --manifest-path exercises/Cargo.toml --bin files3 -- --top 5 --ignore-case README.md
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};

#[derive(Debug, PartialEq)]
pub struct Options {
    pub file: String,
    pub top: usize,
    pub ignore_case: bool,
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut file = None;
    let mut top = 10;
    let mut ignore_case = false;
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--top" => {
                top = iter
                    .next()
                    .and_then(|n| n.parse().ok())
                    .ok_or("--top needs a number")?;
            }
            "--ignore-case" => ignore_case = true,
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            path => file = Some(path.to_string()),
        }
    }
    let file = file.ok_or("missing file")?;
    Ok(Options { file, top, ignore_case })
}

pub fn run(args: &[String], out: &mut impl Write) -> Result<(), String> {
    todo!()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(message) = run(&args, &mut io::stdout()) {
        eprintln!("error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp_file(name: &str, contents: &str) -> PathBuf {
        let dir = std::env::temp_dir().join("rust-quest-tests");
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join(format!("{name}-{}.txt", std::process::id()));
        fs::write(&path, contents).unwrap();
        path
    }

    fn run_with(args: &[&str]) -> Result<String, String> {
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let mut out = Vec::new();
        run(&args, &mut out)?;
        Ok(String::from_utf8(out).unwrap())
    }

    #[test]
    fn counts_the_top_words() {
        let path = temp_file("top", "The cat and the hat. The END!");
        let file = path.to_str().unwrap();
        assert_eq!(run_with(&["--top", "2", file]), Ok("The: 2\nEND: 1\n".to_string()));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn can_ignore_case() {
        let path = temp_file("case", "The cat and the hat. The END!");
        let file = path.to_str().unwrap();
        assert_eq!(run_with(&["--ignore-case", "--top", "2", file]), Ok("the: 3\nand: 1\n".to_string()));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn shows_everything_when_top_is_large() {
        let path = temp_file("all", "b a b");
        let file = path.to_str().unwrap();
        assert_eq!(run_with(&[file]), Ok("b: 2\na: 1\n".to_string()));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn reports_unreadable_files() {
        let result = run_with(&["no/such/file.txt"]);
        assert!(result.unwrap_err().starts_with("cannot read no/such/file.txt"));
    }

    #[test]
    fn passes_argument_errors_on() {
        assert_eq!(run_with(&[]), Err("missing file".to_string()));
    }
}
