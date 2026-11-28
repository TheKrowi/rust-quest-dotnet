// closures2 · Fn, FnMut and FnOnce (reference solution)

/// Calls `f` once and returns its result.
pub fn run_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

/// Calls `f` the given number of times.
pub fn repeat<F: FnMut()>(times: usize, mut f: F) {
    for _ in 0..times {
        f();
    }
}

/// Moves a String into a closure and gets it back out.
pub fn hand_over() -> String {
    let name = String::from("Ferris");
    run_once(move || name)
}

/// Adds 2, three times.
pub fn add_up() -> i32 {
    let mut total = 0;
    repeat(3, || total += 2);
    total
}

fn main() {
    println!("{} {}", hand_over(), add_up());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hands_over() {
        assert_eq!(hand_over(), "Ferris");
    }

    #[test]
    fn adds_up() {
        assert_eq!(add_up(), 6);
    }

    #[test]
    fn plain_closures_still_work() {
        assert_eq!(run_once(|| String::from("hi")), "hi");
        let mut calls = 0;
        repeat(4, || calls += 1);
        assert_eq!(calls, 4);
    }
}
