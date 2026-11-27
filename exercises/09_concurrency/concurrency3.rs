// concurrency3 · 👹 BOSS: The Worker Pool
//
// 🟦 C#    var jobs = Channel.CreateUnbounded<(int, string)>();
//          var results = Channel.CreateUnbounded<(int, int)>();
//          // start N workers that ReadAllAsync from jobs and write to results,
//          // complete the writer, await everything, reorder by index
// 🦀 Rust  std::sync::mpsc: multi-producer, single-consumer channels.
//            let (sender, receiver) = mpsc::channel();
//            sender.send(x)  /  receiver.recv()  /  for x in receiver { ... }
//          A Receiver can't be cloned, so workers share it as Arc<Mutex<Receiver<_>>>.
//          recv() returns Err once every Sender is dropped: that's your
//          "writer.Complete()".
//
// Build a pool of `workers` threads (0 is treated as 1). Each job is a text and
// its result is its word count. Return the results in the ORIGINAL job order.
//
// Plan:
//   1. a jobs channel carrying (index, String), a results channel carrying (index, usize)
//   2. spawn the workers; each loops: lock, recv, unlock, do the work, send the result
//      (take care NOT to hold the lock while working, or your pool runs one job at a time)
//   3. send every job, then drop the job Sender
//   4. drop your own result Sender, then collect results until the channel closes
//   5. join the workers
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn process_jobs(jobs: Vec<String>, workers: usize) -> Vec<usize> {
    todo!()
}

fn main() {
    let jobs = vec!["hello world".to_string(), "one".to_string()];
    println!("{:?}", process_jobs(jobs, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn keeps_the_original_order() {
        let jobs = texts(&["a b c", "hello", "", "one two"]);
        assert_eq!(process_jobs(jobs, 3), vec![3, 1, 0, 2]);
    }

    #[test]
    fn zero_workers_means_one() {
        assert_eq!(process_jobs(texts(&["x y"]), 0), vec![2]);
    }

    #[test]
    fn handles_no_jobs() {
        assert_eq!(process_jobs(Vec::new(), 4), Vec::<usize>::new());
    }

    #[test]
    fn handles_many_jobs() {
        let jobs: Vec<String> = (0..200).map(|i| "w ".repeat(i % 7)).collect();
        let expected: Vec<usize> = (0..200).map(|i| i % 7).collect();
        assert_eq!(process_jobs(jobs, 8), expected);
    }
}
