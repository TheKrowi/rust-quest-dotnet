// files3 · The Word Counter CLI (reference solution)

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
    let options = parse_args(args)?;
    let text = fs::read_to_string(&options.file)
        .map_err(|error| format!("cannot read {}: {error}", options.file))?;

    let mut counts: HashMap<String, usize> = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphanumeric());
        if word.is_empty() {
            continue;
        }
        let word = if options.ignore_case { word.to_lowercase() } else { word.to_string() };
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|(word_a, count_a), (word_b, count_b)| {
        count_b.cmp(count_a).then_with(|| word_a.cmp(word_b))
    });
    for (word, count) in ranked.into_iter().take(options.top) {
        writeln!(out, "{word}: {count}").map_err(|e| e.to_string())?;
    }
    Ok(())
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
