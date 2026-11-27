// iterators2 · Lazy by default
//
// 🟦 C#    Enumerable.Range(1, n).Where(x => x % 3 == 0).Select(x => x * x).Sum()
//          a.Zip(b, (x, y) => x * y).Sum()
//          items.Select((item, i) => $"{i}:{item}")
// 🦀 Rust  (1..=n).filter(...).map(...).sum()
//          a.iter().zip(b).map(|(x, y)| x * y).sum()
//          items.iter().enumerate().map(|(i, item)| ...)
//
// Like LINQ, Rust iterators are lazy: nothing runs until something consumes
// them (sum, collect, find, a for loop...). Unlike LINQ, the whole chain is
// compiled down to a plain loop, with no allocations and no virtual calls. Iterator
// code is usually as fast as the hand-written loop, sometimes faster.
//
// ✅ Replace the todo!()s and fix `first_long_upper`.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// The sum of the squares of all multiples of 3 in 1..=n.
pub fn sum_of_squares_of_multiples_of_3(n: u32) -> u32 {
    todo!()
}

/// The dot product: a[0]*b[0] + a[1]*b[1] + ...
pub fn dot(a: &[i64], b: &[i64]) -> i64 {
    todo!()
}

/// ["a", "b"] -> ["0:a", "1:b"]
pub fn numbered(items: &[&str]) -> Vec<String> {
    todo!()
}

/// The first word longer than 5 characters, upper-cased.
/// `calls` counts how many words got upper-cased. This version upper-cases
/// EVERY word before searching: make it lazy so it stops at the first match.
pub fn first_long_upper(words: &[&str], calls: &mut u32) -> Option<String> {
    let upper: Vec<String> = words
        .iter()
        .map(|w| {
            *calls += 1;
            w.to_uppercase()
        })
        .collect();
    upper.into_iter().find(|w| w.len() > 5)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges() {
        assert_eq!(sum_of_squares_of_multiples_of_3(10), 9 + 36 + 81);
        assert_eq!(sum_of_squares_of_multiples_of_3(2), 0);
    }

    #[test]
    fn zips() {
        assert_eq!(dot(&[1, 2, 3], &[4, 5, 6]), 32);
        assert_eq!(dot(&[], &[]), 0);
    }

    #[test]
    fn enumerates() {
        assert_eq!(numbered(&["a", "b", "c"]), vec!["0:a", "1:b", "2:c"]);
    }

    #[test]
    fn is_lazy() {
        let mut calls = 0;
        let words = ["hi", "rust", "iterators", "are", "lazy"];
        assert_eq!(first_long_upper(&words, &mut calls), Some("ITERATORS".to_string()));
        assert_eq!(calls, 3, "only the first three words should be upper-cased");
    }
}
