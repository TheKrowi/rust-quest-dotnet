// lifetimes2 · Structs that borrow (reference solution)

pub struct Highlighter<'a> {
    text: &'a str,
}

impl<'a> Highlighter<'a> {
    pub fn new(text: &'a str) -> Highlighter<'a> {
        Highlighter { text }
    }

    // `'a`, not the elided `&self` lifetime: the slices point into the text.
    pub fn sentences(&self) -> Vec<&'a str> {
        self.text
            .split('.')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn sentence_with(&self, word: &str) -> Option<&'a str> {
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
        }
        assert_eq!(found, Some("Rust is fast"));
        assert_eq!(sentences.len(), 2);
    }
}
