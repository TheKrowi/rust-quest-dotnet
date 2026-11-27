// collections2 · HashMap and the entry API (reference solution)

use std::collections::HashMap;

pub fn word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

pub fn most_common(counts: &HashMap<String, usize>) -> Option<(&str, usize)> {
    let mut best: Option<(&str, usize)> = None;
    for (word, &count) in counts {
        let better = match best {
            None => true,
            Some((best_word, best_count)) => {
                count > best_count || (count == best_count && word.as_str() < best_word)
            }
        };
        if better {
            best = Some((word.as_str(), count));
        }
    }
    best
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
