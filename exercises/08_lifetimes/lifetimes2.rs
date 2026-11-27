// lifetimes2 · Structs that borrow
//
// 🟦 C#    ref struct Highlighter { ReadOnlySpan<char> text; }   // a view, no copy
//          // the compiler stops a ref struct from escaping to the heap
// 🦀 Rust  struct Highlighter<'a> { text: &'a str }
//          // "a Highlighter can't outlive the text it points into"
//
// A struct that holds a reference must say how long that reference is valid.
// In return you get zero-copy views over data, checked at compile time, with
// none of ref struct's restrictions.
//
// Watch out for the methods: with elision, `fn sentences(&self) -> Vec<&str>`
// means "borrowed from self", i.e. from the Highlighter. But the slices really
// point into the original text, which can outlive the Highlighter. The last test
// checks exactly that.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub struct Highlighter {
    text: &str,
}

impl Highlighter {
    pub fn new(text: &str) -> Highlighter {
        Highlighter { text }
    }

    /// The text split into sentences on '.', trimmed, without empty ones.
    pub fn sentences(&self) -> Vec<&str> {
        self.text
            .split('.')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// The first sentence that contains `word`.
    pub fn sentence_with(&self, word: &str) -> Option<&str> {
        self.sentences().into_iter().find(|s| s.contains(word))
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_sentences() {
        let h = Highlighter::new("One. Two.  Three...");
        assert_eq!(h.sentences(), vec!["One", "Two", "Three"]);
    }

    #[test]
    fn finds_sentences() {
        let h = Highlighter::new("Rust is fast. Rust is safe.");
        assert_eq!(h.sentence_with("safe"), Some("Rust is safe"));
        assert_eq!(h.sentence_with("slow"), None);
    }

    #[test]
    fn results_outlive_the_highlighter() {
        let text = String::from("Rust is fast. Rust is safe.");
        let found;
        let sentences;
        {
            let h = Highlighter::new(&text);
            found = h.sentence_with("fast");
            sentences = h.sentences();
        } // `h` is dropped here, `text` is not
        assert_eq!(found, Some("Rust is fast"));
        assert_eq!(sentences.len(), 2);
    }
}
