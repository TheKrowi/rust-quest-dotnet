// concurrency1 · Threads and `move`
//
// 🟦 C#    var tasks = numbers.Select(n => Task.Run(() => n * n));
//          var squares = await Task.WhenAll(tasks);
//          // closures capture variables by reference; the GC keeps them alive
// 🦀 Rust  thread::spawn(move || n * n)
//          // a spawned thread may outlive the current function, so it can't borrow
//          // its locals; `move` hands it its own copy or ownership instead
//
// Need threads that DO borrow local data? `thread::scope` guarantees every thread
// finishes before the scope ends, so borrowing is safe again. Think Parallel.ForEach
// over a local array, with the compiler checking you didn't keep a reference.
//
// (async/await exists too, but needs a runtime crate like tokio. These exercises
// stick to the standard library.)
//
// ✅ Make it compile, replace the todo!(), and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::thread;

/// Squares each number on its own thread. Results stay in input order.
pub fn parallel_squares(numbers: Vec<u64>) -> Vec<u64> {
    let mut handles = Vec::new();
    for n in numbers {
        handles.push(thread::spawn(|| n * n));
    }
    handles.into_iter().map(|h| h.join().unwrap()).collect()
}

/// Counts the words in each chunk on its own thread, borrowing the chunks
/// (no cloning, no Arc), and returns the total.
pub fn parallel_word_count(chunks: &[&str]) -> usize {
    todo!("use std::thread::scope")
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
