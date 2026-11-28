//! Turns cargo's output into a short, beginner-friendly explanation:
//! what went wrong, on which line, what Rust suggests, and what it means.

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Diagnosis {
    /// The code doesn't compile. Describes the FIRST error only.
    CompileError {
        code: Option<String>,
        message: String,
        line: Option<usize>,
        column: Option<usize>,
        /// The offending line of code.
        source: Option<String>,
        /// What the compiler wrote next to the ^^^ markers.
        label: Option<String>,
        /// The compiler's "help:" advice.
        help: Option<String>,
        /// The compiler's suggested replacement line, if it gave one.
        suggestion: Option<String>,
        explanation: &'static str,
        error_count: usize,
    },
    /// It compiles, but a test fails.
    TestFailure {
        test: Option<String>,
        message: String,
        left: Option<String>,
        right: Option<String>,
        line: Option<usize>,
    },
    /// A `todo!()` placeholder is still in the code.
    Todo { line: Option<usize> },
}

/// Removes ANSI colour codes (`ESC [ ... letter`).
pub fn strip_ansi(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' && chars.peek() == Some(&'[') {
            chars.next();
            for c in chars.by_ref() {
                if c.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn diagnose(output: &str) -> Option<Diagnosis> {
    let text = strip_ansi(output);
    let lines: Vec<&str> = text.lines().collect();
    compile_error(&lines).or_else(|| test_failure(&lines))
}

fn is_error_header(line: &str) -> bool {
    (line.starts_with("error[") || line.starts_with("error: "))
        && !line.starts_with("error: could not compile")
        && !line.starts_with("error: test failed")
        && !line.starts_with("error: aborting")
}

/// `  --> 00_tutorial\tutorial2.rs:36:29` -> (36, 29)
fn location(line: &str) -> Option<(usize, usize)> {
    let rest = line.trim_start().strip_prefix("-->")?.trim();
    let mut parts = rest.rsplitn(3, ':');
    let column = parts.next()?.trim().parse().ok()?;
    let line = parts.next()?.trim().parse().ok()?;
    Some((line, column))
}

/// `36 |     format!(...)` or `36 +     format!(...)` -> (36, '|' or '+', code)
fn numbered(line: &str) -> Option<(usize, char, &str)> {
    let trimmed = line.trim_start();
    let digits = trimmed.find(|c: char| !c.is_ascii_digit())?;
    if digits == 0 {
        return None;
    }
    let number = trimmed[..digits].parse().ok()?;
    let rest = &trimmed[digits..];
    let rest = rest.strip_prefix(' ')?;
    let mut chars = rest.chars();
    let marker = chars.next()?;
    if !matches!(marker, '|' | '+' | '-' | '~') {
        return None;
    }
    let code = chars.as_str();
    Some((number, marker, code.strip_prefix(' ').unwrap_or(code)))
}

fn compile_error(lines: &[&str]) -> Option<Diagnosis> {
    let start = lines.iter().position(|l| is_error_header(l))?;
    let header = lines[start];
    let (code, message) = match header.strip_prefix("error[") {
        Some(rest) => {
            let (code, message) = rest.split_once("]:")?;
            (Some(code.to_string()), message.trim().to_string())
        }
        None => (None, header["error:".len()..].trim().to_string()),
    };

    // The block of this error ends where the next error/warning/note starts.
    let end = lines[start + 1..]
        .iter()
        .position(|l| {
            l.starts_with("error")
                || l.starts_with("warning")
                || l.starts_with("For more information")
        })
        .map_or(lines.len(), |i| start + 1 + i);
    let block = &lines[start + 1..end];

    let (line, column) = block
        .iter()
        .find_map(|l| location(l))
        .map_or((None, None), |(l, c)| (Some(l), Some(c)));

    let mut source = None;
    let mut label = None;
    if let Some(line) = line {
        if let Some(i) = block
            .iter()
            .position(|l| numbered(l).is_some_and(|(n, m, _)| n == line && m == '|'))
        {
            source = numbered(block[i]).map(|(_, _, code)| code.trim().to_string());
            label = block.get(i + 1).and_then(|l| {
                let after = l.trim_start().strip_prefix('|')?;
                let carets = after.find('^')?;
                let label = after[carets..].trim_start_matches(['^', '-', ' ']).trim();
                (!label.is_empty()).then(|| label.to_string())
            });
        }
    }

    let help_index = block
        .iter()
        .position(|l| l.trim_start().starts_with("help:"));
    let mut help = help_index.map(|i| block[i].trim_start()["help:".len()..].trim().to_string());
    if help.is_none() {
        // Inline help, e.g. `^ help: add `;` here`
        help = label
            .as_deref()
            .and_then(|l| l.strip_prefix("help:"))
            .map(|h| h.trim().to_string());
        if help.is_some() {
            label = None; // the label *was* the help; don't show it twice
        }
    }
    let suggestion = help_index.and_then(|i| {
        let after = &block[i + 1..];
        after
            .iter()
            .filter_map(|l| numbered(l))
            .find(|(_, marker, _)| *marker == '+')
            .or_else(|| {
                after
                    .iter()
                    .filter_map(|l| numbered(l))
                    .find(|(_, m, _)| *m == '|')
            })
            .map(|(_, _, code)| code.trim().to_string())
    });

    let error_count = lines
        .iter()
        .find_map(|l| {
            let rest = l.split("due to ").nth(1)?;
            rest.split_whitespace().next()?.parse().ok()
        })
        .unwrap_or(1);

    Some(Diagnosis::CompileError {
        explanation: explain(code.as_deref(), &message),
        code,
        message,
        line,
        column,
        source,
        label,
        help,
        suggestion,
        error_count,
    })
}

fn test_failure(lines: &[&str]) -> Option<Diagnosis> {
    let panic_index = lines.iter().position(|l| l.contains("panicked at "))?;
    let panic_line = lines[panic_index];
    let line = panic_line
        .split("panicked at ")
        .nth(1)
        .and_then(|loc| loc.trim_end_matches(':').rsplit(':').nth(1))
        .and_then(|n| n.parse().ok());
    let message = lines
        .get(panic_index + 1)
        .map(|l| l.trim().to_string())
        .unwrap_or_default();
    if message.starts_with("not yet implemented") {
        return Some(Diagnosis::Todo { line });
    }
    let test = lines[..panic_index]
        .iter()
        .rev()
        .find_map(|l| l.strip_prefix("---- ")?.strip_suffix(" stdout ----"))
        .map(|t| t.trim_start_matches("tests::").to_string());
    let value = |prefix: &str| {
        lines[panic_index..].iter().take(6).find_map(|l| {
            l.trim_start()
                .strip_prefix(prefix)
                .map(|v| v.trim().to_string())
        })
    };
    Some(Diagnosis::TestFailure {
        test,
        message,
        left: value("left:"),
        right: value("right:"),
        line,
    })
}

/// Plain-English explanations of the errors a beginner meets most often.
fn explain(code: Option<&str>, message: &str) -> &'static str {
    match code {
        Some("E0384") => {
            "You're changing a variable that wasn't declared as changeable. In Rust, `let x = 5;` can never change, like a C# `readonly` field. Write `let mut x = 5;` if it needs to change."
        }
        Some("E0425") => {
            "Rust can't find anything with this name. Usually it's a typo, or the variable was declared somewhere this code can't see. Check the spelling: the help line often suggests the right name."
        }
        Some("E0412" | "E0433" | "E0432") => {
            "Rust doesn't know this type or module. It's like a missing `using` in C#: add a `use` line at the top of the file (for example `use std::collections::HashMap;`), or check the spelling."
        }
        Some("E0308") => {
            "Mismatched types: the code produces one type where another one is expected, for example a number where text is expected. Rust never converts types for you. A classic cause: a `;` after the last line of a function, which throws the value away so the function returns `()` (nothing)."
        }
        Some("E0382") => {
            "This value was *moved*: it was handed over to a function or another variable, so it can't be used here any more. Lend it instead with `&value`, or make a copy with `.clone()`."
        }
        Some("E0502" | "E0499") => {
            "You're changing something while it's also being used somewhere else. Rust allows many readers OR one writer at a time, never both. That's how it prevents C#'s 'Collection was modified' errors at compile time."
        }
        Some("E0596") => {
            "You're changing a value through something that isn't allowed to change it. Add `mut` to the variable (`let mut x`), or pass `&mut x` instead of `&x`."
        }
        Some("E0594") => {
            "You're assigning to something that isn't mutable. Declare it with `let mut`, or if it's captured by a closure or thread, it may need a different approach (see the exercise text)."
        }
        Some("E0507") => {
            "You're trying to take ownership of something you only borrowed. Borrow it with `&` instead, or make a copy with `.clone()`."
        }
        Some("E0106") => {
            "This reference needs a lifetime: Rust wants to know how long it stays valid. Add a lifetime parameter like `<'a>` and use it: `&'a str`."
        }
        Some("E0597") => {
            "Something still points at a value that has already been cleaned up. Make the value live longer (declare it earlier), or keep an owned copy instead of a reference."
        }
        Some("E0373") => {
            "A thread or closure may live longer than the variables it borrows. Put `move` in front of the closure (`move || ...`) so it takes its own copy."
        }
        Some("E0277") => {
            "A type is missing a required trait (a capability, like an interface in C#). The message names the trait, for example `Display` to print with {} or `Send` to cross threads."
        }
        Some("E0599") => {
            "This method doesn't exist on this type, like calling a method a C# class doesn't have. Maybe it comes from a trait you still need to implement or #[derive(...)]."
        }
        Some("E0369") => {
            "This operator (like `==`, `>` or `+`) isn't defined for this type. Add it by deriving or implementing the matching trait: PartialEq for ==, PartialOrd for >, Add for +."
        }
        Some("E0004") => {
            "Your `match` doesn't handle every possible case. Add the missing case(s) the message lists, or a `_ => ...` catch-all."
        }
        Some("E0061") => {
            "This function is called with the wrong number of arguments. Compare the call with the function's definition."
        }
        Some("E0063") => {
            "You're creating a struct without filling in all of its fields. Add the missing field(s) the message lists."
        }
        Some("E0603" | "E0624" | "E0616") => {
            "This item (a function, method, field or type) is private to its module. In Rust everything is private unless marked `pub` (or `pub(crate)`, like C#'s internal). Either mark it, or use the public API the module offers."
        }
        Some("E0072") => {
            "This type contains itself directly, so it would be infinitely large. Put the inner value behind a pointer, usually `Box<T>`, which always has the size of one pointer."
        }
        Some("E0525") => {
            "This closure gives away (moves out) something it captured, so it can only be called once (FnOnce), but it's used where a closure that can be called again (Fn or FnMut) is required."
        }
        _ if message.contains("positional argument")
            || message.contains("argument never used")
            || message.contains("named argument") =>
        {
            "The format string and its arguments don't match: count the {} placeholders and the values after the text. format!, println! and friends are macros, so Rust checks this at compile time."
        }
        _ if message.starts_with("no rules expected")
            || message.contains("unexpected end of macro invocation") =>
        {
            "A macro was called with input that none of its rules match. Compare the call with the macro_rules! patterns: often a repetition like $( ... ),* is missing, so a comma or a second item isn't expected."
        }
        _ if message.starts_with("expected")
            || message.starts_with("unexpected")
            || message.contains("mismatched closing delimiter") =>
        {
            "A syntax error: Rust couldn't read the code at all. Usually something small is missing, like a `;`, `)` or `}`. Look at where the ^ points: the fix is usually right there or just before it."
        }
        _ => {
            "Read the message and the line it points at. The 'help:' part, if there is one, usually tells you what to change. Stuck? Use the 💡 Hint button."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TYPO: &str = "error[E0425]: cannot find value `nmae` in this scope
  --> 00_tutorial\\tutorial2.rs:36:29
   |
36 |     format!(\"Welcome, {}!\", nmae)
   |                             ^^^^ not found in this scope
   |
help: a local variable with a similar name exists
   |
36 -     format!(\"Welcome, {}!\", nmae)
36 +     format!(\"Welcome, {}!\", name)
   |

For more information about this error, try `rustc --explain E0425`.
error: could not compile `exercises` (bin \"tutorial2\" test) due to 1 previous error
";

    const SYNTAX: &str = "error: expected `;`, found `points`
  --> 00_tutorial\\tutorial3.rs:32:38
   |
32 |     let points = wins * 3 - loses * 2
   |                                      ^ help: add `;` here
33 |     points
   |     ------ unexpected token

error[E0425]: cannot find value `loses` in this scope
  --> 00_tutorial\\tutorial3.rs:32:29
   |
32 |     let points = wins * 3 - loses * 2
   |                             ^^^^^ not found in this scope
   |
help: a local variable with a similar name exists
   |
32 |     let points = wins * 3 - losses * 2
   |                                +

error: could not compile `exercises` (bin \"tutorial3\" test) due to 2 previous errors
";

    const ASSERT: &str = "---- tests::greets_ferris stdout ----

thread 'tests::greets_ferris' (10388) panicked at 00_tutorial\\tutorial1.rs:46:9:
assertion `left == right` failed
  left: \"Hello, World!\"
 right: \"Hello, Ferris!\"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
";

    #[test]
    fn explains_a_typo() {
        let Some(Diagnosis::CompileError {
            code,
            line,
            column,
            source,
            label,
            help,
            suggestion,
            error_count,
            ..
        }) = diagnose(TYPO)
        else {
            panic!("expected a compile error");
        };
        assert_eq!(code.as_deref(), Some("E0425"));
        assert_eq!((line, column), (Some(36), Some(29)));
        assert_eq!(source.as_deref(), Some("format!(\"Welcome, {}!\", nmae)"));
        assert_eq!(label.as_deref(), Some("not found in this scope"));
        assert_eq!(
            help.as_deref(),
            Some("a local variable with a similar name exists")
        );
        assert_eq!(
            suggestion.as_deref(),
            Some("format!(\"Welcome, {}!\", name)")
        );
        assert_eq!(error_count, 1);
    }

    #[test]
    fn explains_a_syntax_error_first() {
        let Some(Diagnosis::CompileError {
            code,
            message,
            line,
            help,
            error_count,
            explanation,
            ..
        }) = diagnose(SYNTAX)
        else {
            panic!("expected a compile error");
        };
        assert_eq!(code, None);
        assert_eq!(message, "expected `;`, found `points`");
        assert_eq!(line, Some(32));
        assert_eq!(help.as_deref(), Some("add `;` here"));
        assert_eq!(error_count, 2);
        assert!(explanation.starts_with("A syntax error"));
    }

    #[test]
    fn explains_a_failing_test() {
        assert_eq!(
            diagnose(ASSERT),
            Some(Diagnosis::TestFailure {
                test: Some("greets_ferris".to_string()),
                message: "assertion `left == right` failed".to_string(),
                left: Some("\"Hello, World!\"".to_string()),
                right: Some("\"Hello, Ferris!\"".to_string()),
                line: Some(46),
            })
        );
    }

    #[test]
    fn spots_todo() {
        let output = "thread 'tests::x' (1) panicked at 01_basics\\basics3.rs:29:5:\nnot yet implemented: convert the reading\n";
        assert_eq!(diagnose(output), Some(Diagnosis::Todo { line: Some(29) }));
    }

    #[test]
    fn strips_colours() {
        assert_eq!(
            strip_ansi("\u{1b}[1m\u{1b}[91merror\u{1b}[0m: x"),
            "error: x"
        );
    }
}
