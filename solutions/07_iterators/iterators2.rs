// iterators2 · Lazy by default (reference solution)

pub fn sum_of_squares_of_multiples_of_3(n: u32) -> u32 {
    (1..=n).filter(|x| x % 3 == 0).map(|x| x * x).sum()
}

pub fn dot(a: &[i64], b: &[i64]) -> i64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn numbered(items: &[&str]) -> Vec<String> {
    items
        .iter()
        .enumerate()
        .map(|(i, item)| format!("{i}:{item}"))
        .collect()
}

pub fn first_long_upper(words: &[&str], calls: &mut u32) -> Option<String> {
    words
        .iter()
        .map(|w| {
            *calls += 1;
            w.to_uppercase()
        })
        .find(|w| w.len() > 5)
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
