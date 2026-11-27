// collections2 · HashMap and the entry API
//
// 🟦 C#    if (counts.TryGetValue(word, out var c)) counts[word] = c + 1;
//          else counts[word] = 1;
//          // or: CollectionsMarshal.GetValueRefOrAddDefault(...) if you're brave
// 🦀 Rust  *counts.entry(word).or_insert(0) += 1;
//
// `entry` looks the key up ONCE and gives you a handle to the slot: occupied or
// vacant. It's the idiomatic way to do "get or add" in Rust.
//
// ✅ Fill in the TODO and the todo!(), and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::HashMap;

/// How often each word appears. Case-insensitive, punctuation stripped.
pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        // TODO: count `word`
    }
    counts
}

/// The most frequent word and its count. On a tie, the alphabetically first word.
/// None for an empty map.
pub fn most_common(counts: &HashMap<String, usize>) -> Option<(&str, usize)> {
    todo!()
}

fn main() {
    println!("{:?}", word_count("the quick brown fox jumps over the lazy dog"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words() {
        let counts = word_count("The cat and the hat. THE END!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts["end"], 1);
        assert_eq!(counts.get("dog"), None);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn finds_the_most_common_word() {
        let counts = word_count("b a b a c");
        assert_eq!(most_common(&counts), Some(("a", 2)));

        let counts = word_count("rust rust rust go");
        assert_eq!(most_common(&counts), Some(("rust", 3)));
    }

    #[test]
    fn handles_empty_input() {
        let counts = word_count("  ... !!! ");
        assert!(counts.is_empty());
        assert_eq!(most_common(&counts), None);
    }
}
