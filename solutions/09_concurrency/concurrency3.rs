// concurrency3 · The Worker Pool (reference solution)

use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

pub fn process_jobs(jobs: Vec<String>, workers: usize) -> Vec<usize> {
    let job_count = jobs.len();
    let (job_sender, job_receiver) = mpsc::channel::<(usize, String)>();
    let job_receiver = Arc::new(Mutex::new(job_receiver));
    let (result_sender, result_receiver) = mpsc::channel::<(usize, usize)>();

    let mut handles = Vec::new();
    for _ in 0..workers.max(1) {
        let job_receiver = Arc::clone(&job_receiver);
        let result_sender = result_sender.clone();
        handles.push(thread::spawn(move || {
            loop {
                // The guard is a temporary, so the lock is released at the end of this statement.
                let next = job_receiver.lock().unwrap().recv();
                match next {
                    Ok((index, job)) => {
                        let words = job.split_whitespace().count();
                        result_sender.send((index, words)).unwrap();
                    }
                    Err(_) => break, // every job Sender is gone: no more work
                }
            }
        }));
    }
    drop(result_sender);

    for (index, job) in jobs.into_iter().enumerate() {
        job_sender.send((index, job)).unwrap();
    }
    drop(job_sender);

    let mut results = vec![0; job_count];
    for (index, words) in result_receiver {
        results[index] = words;
    }
    for handle in handles {
        handle.join().unwrap();
    }
    results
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
