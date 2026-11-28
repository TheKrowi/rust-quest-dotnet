// strings2 · UTF-8, bytes and chars
//
// 🟦 C#    "héllo".Length          // 5: counts UTF-16 code units (an emoji counts as 2!)
//          s.Substring(0, 2)      // cuts by UTF-16 units
// 🦀 Rust  "héllo".len()           // 6: counts BYTES of UTF-8 (é takes 2 bytes)
//          "héllo".chars().count() // 5: counts characters
//          &s[0..2]               // slices by BYTE position, and panics if that
//                                 // position is in the middle of a character
//
// Rust strings are always valid UTF-8. Great for correctness, but "the n-th
// character" is not an instant index like in C#: you walk the characters with
// .chars() (the characters) or .char_indices() (each character with its byte position).
//
// ✅ Fix the functions so the tests pass. One of them crashes right now.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// The number of characters (not bytes).
pub fn char_count(text: &str) -> usize {
    text.len()
}

/// The first `n` characters, or all of the text if it is shorter.
pub fn first_chars(text: &str, n: usize) -> &str {
    &text[..n]
}

/// The characters in reverse order: "crab🦀" -> "🦀barc".
pub fn reverse(text: &str) -> String {
    todo!()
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
