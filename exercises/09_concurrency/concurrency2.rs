// concurrency2 · Shared state
//
// 🟦 C#    private int _count; private readonly object _sync = new();
//          lock (_sync) { _count++; }           // forget the lock -> silent data race
// 🦀 Rust  let count = Arc::new(Mutex::new(0));
//          *count.lock().unwrap() += 1;         // the data lives INSIDE the mutex
//
// In Rust you can't reach the data without taking the lock, because the Mutex
// owns it. And the compiler tracks which types are safe to share between threads:
//   Send  can be moved to another thread
//   Sync  can be shared between threads by reference
//   Rc<T>  single-threaded reference counting: NOT Send
//   Arc<T> atomic reference counting: Send + Sync (when T is)
// A data race is a compile error, not a bug report three weeks after release.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::thread;

/// `threads` threads each increment a shared counter `increments` times.
pub fn concurrent_counter(threads: usize, increments: usize) -> usize {
    let counter = 0;
    let mut handles = Vec::new();
    for _ in 0..threads {
        handles.push(thread::spawn(move || {
            for _ in 0..increments {
                counter += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    counter
}

/// Splits `data` into `threads` chunks, sums each chunk on its own thread,
/// and adds up the results. (`threads` == 0 is treated as 1.)
pub fn parallel_sum(data: Vec<u64>, threads: usize) -> u64 {
    let threads = threads.max(1);
    let data = Rc::new(data);
    let chunk = data.len().div_ceil(threads).max(1);
    let mut handles = Vec::new();
    for t in 0..threads {
        let data = Rc::clone(&data);
        handles.push(thread::spawn(move || {
            let start = (t * chunk).min(data.len());
            let end = ((t + 1) * chunk).min(data.len());
            data[start..end].iter().sum::<u64>()
        }));
    }
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_every_increment() {
        assert_eq!(concurrent_counter(8, 1000), 8000);
        assert_eq!(concurrent_counter(0, 1000), 0);
    }

    #[test]
    fn sums_in_parallel() {
        assert_eq!(parallel_sum((1..=100).collect(), 4), 5050);
        assert_eq!(parallel_sum((1..=10).collect(), 3), 55);
        assert_eq!(parallel_sum((1..=10).collect(), 16), 55);
        assert_eq!(parallel_sum(vec![], 3), 0);
        assert_eq!(parallel_sum(vec![7], 0), 7);
    }
}
