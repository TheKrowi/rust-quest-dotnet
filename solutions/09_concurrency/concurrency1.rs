// concurrency1 · Threads and `move` (reference solution)

use std::thread;

pub fn parallel_squares(numbers: Vec<u64>) -> Vec<u64> {
    let mut handles = Vec::new();
    for n in numbers {
        handles.push(thread::spawn(move || n * n));
    }
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

pub fn parallel_word_count(chunks: &[&str]) -> usize {
    thread::scope(|scope| {
        let handles: Vec<_> = chunks
            .iter()
            .map(|chunk| scope.spawn(move || chunk.split_whitespace().count()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(parallel_squares(vec![1, 2, 3, 4]), vec![1, 4, 9, 16]);
        assert_eq!(parallel_squares(vec![]), Vec::<u64>::new());
    }

    #[test]
    fn counts_words() {
        let text = String::from("the quick brown fox");
        let chunks = [text.as_str(), "jumps over", "", "the lazy dog"];
        assert_eq!(parallel_word_count(&chunks), 9);
    }
}
