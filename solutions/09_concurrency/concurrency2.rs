// concurrency2 · Shared state (reference solution)

use std::sync::{Arc, Mutex};
use std::thread;

pub fn concurrent_counter(threads: usize, increments: usize) -> usize {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..threads {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..increments {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let total = *counter.lock().unwrap();
    total
}

pub fn parallel_sum(data: Vec<u64>, threads: usize) -> u64 {
    let threads = threads.max(1);
    let data = Arc::new(data);
    let chunk = data.len().div_ceil(threads).max(1);
    let mut handles = Vec::new();
    for t in 0..threads {
        let data = Arc::clone(&data);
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
