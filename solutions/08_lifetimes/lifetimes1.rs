// lifetimes1 · Who lives longer? (reference solution)

pub fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

// Only `text` is tied to the result, so `prefix` may be short-lived.
pub fn strip<'a>(text: &'a str, prefix: &str) -> &'a str {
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
        }
        assert_eq!(rest, "example.com");
    }
}
