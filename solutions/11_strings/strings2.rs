// strings2 · UTF-8, bytes and chars (reference solution)

/// The number of characters (not bytes).
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

/// The first `n` characters, or all of the text if it is shorter.
pub fn first_chars(text: &str, n: usize) -> &str {
    match text.char_indices().nth(n) {
        Some((byte_index, _)) => &text[..byte_index],
        None => text,
    }
}

/// The characters in reverse order: "crab🦀" -> "🦀barc".
pub fn reverse(text: &str) -> String {
    text.chars().rev().collect()
}

fn main() {
    println!("{}", reverse("héllo"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_characters() {
        assert_eq!(char_count("hello"), 5);
        assert_eq!(char_count("héllo"), 5);
        assert_eq!(char_count("🦀"), 1);
    }

    #[test]
    fn takes_the_first_characters() {
        assert_eq!(first_chars("héllo", 2), "hé");
        assert_eq!(first_chars("🦀🦀🦀", 1), "🦀");
        assert_eq!(first_chars("abc", 10), "abc");
    }

    #[test]
    fn reverses() {
        assert_eq!(reverse("crab🦀"), "🦀barc");
        assert_eq!(reverse(""), "");
    }
}
