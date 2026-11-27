// lifetimes1 · Who lives longer?
//
// 🟦 C#    string Longest(string a, string b) => a.Length >= b.Length ? a : b;
//          // the GC keeps both strings alive as long as anyone points at them
// 🦀 Rust  fn longest<'a>(a: &'a str, b: &'a str) -> &'a str
//
// There's no GC, so when a function returns a reference the compiler needs to
// know WHICH input it borrows from: it must not outlive that input. A lifetime
// parameter like 'a is a label that says how the inputs and the output are related.
// It doesn't change how long anything lives; it describes it so the compiler can check.
//
// Usually you don't write them (lifetime "elision"):
//   fn first_word(text: &str) -> &str      one input reference, so the output borrows from it
//   fn name(&self) -> &str                 methods: the output borrows from self
// You only write them when the compiler can't guess, like below.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// No annotation needed: one input reference, so elision applies.
pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

/// The longer of the two strings (the first one on a tie).
pub fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

/// `text` without `prefix` at the start (or all of `text` if it doesn't start with it).
/// It compiles, but the lifetimes are too strict. See the last test.
pub fn strip<'a>(text: &'a str, prefix: &'a str) -> &'a str {
    text.strip_prefix(prefix).unwrap_or(text)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_words() {
        assert_eq!(first_word("hello rusty world"), "hello");
        assert_eq!(first_word("   "), "");
    }

    #[test]
    fn longest_wins() {
        assert_eq!(longest("ferris", "crab"), "ferris");
        assert_eq!(longest("a", "bc"), "bc");
        assert_eq!(longest("ab", "cd"), "ab");
    }

    #[test]
    fn the_result_only_borrows_from_text() {
        let text = String::from("https://example.com");
        let rest;
        {
            let prefix = String::from("https://");
            rest = strip(&text, &prefix);
        } // `prefix` is dropped here, but `rest` points into `text`, so that should be fine...
        assert_eq!(rest, "example.com");
    }
}
