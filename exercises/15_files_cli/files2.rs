// files2 · Command-line arguments
//
// 🟦 C#    static void Main(string[] args)        // args doesn't include the program name
//          or System.CommandLine for real parsing
// 🦀 Rust  let args: Vec<String> = std::env::args().skip(1).collect();
//          // env::args() starts with the program's own path, hence skip(1)
//
// The standard library hands you the raw strings; parsing them is up to you
// (bigger tools use the `clap` crate, Rust's System.CommandLine). Keeping the
// parsing in a function that takes &[String] makes it easy to test.
//
// Parse:  [--top N] [--ignore-case] <file>    (in any order)
//   --top N          how many results to show (default 10)
//   --ignore-case    treat "The" and "the" as the same word
//   <file>           the file to read (required)
// Errors (exactly these texts):
//   no file                    -> "missing file"
//   --top without a number     -> "--top needs a number"
//   any other --something      -> "unknown option --something"
//
// Try it after you solve it:
//   cargo run -q --manifest-path exercises/Cargo.toml --bin files2 -- --top 3 README.md
// (Everything after the lone `--` goes to your program instead of to cargo.)
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

#[derive(Debug, PartialEq)]
pub struct Options {
    pub file: String,
    pub top: usize,
    pub ignore_case: bool,
}

pub fn parse_args(args: &[String]) -> Result<Options, String> {
    todo!()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Ok(options) => println!("{options:?}"),
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!("usage: files2 [--top N] [--ignore-case] <file>");
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn just_a_file() {
        assert_eq!(
            parse_args(&args(&["notes.txt"])),
            Ok(Options { file: "notes.txt".into(), top: 10, ignore_case: false })
        );
    }

    #[test]
    fn options_in_any_order() {
        let expected = Ok(Options { file: "notes.txt".into(), top: 3, ignore_case: true });
        assert_eq!(parse_args(&args(&["--top", "3", "--ignore-case", "notes.txt"])), expected);
        assert_eq!(parse_args(&args(&["notes.txt", "--ignore-case", "--top", "3"])), expected);
    }

    #[test]
    fn reports_mistakes() {
        assert_eq!(parse_args(&args(&[])), Err("missing file".to_string()));
        assert_eq!(parse_args(&args(&["--top"])), Err("--top needs a number".to_string()));
        assert_eq!(parse_args(&args(&["--top", "many", "a.txt"])), Err("--top needs a number".to_string()));
        assert_eq!(parse_args(&args(&["--verbose", "a.txt"])), Err("unknown option --verbose".to_string()));
    }
}
