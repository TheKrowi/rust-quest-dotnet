// files2 · Command-line arguments (reference solution)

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
