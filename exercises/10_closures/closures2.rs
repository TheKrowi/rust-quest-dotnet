// closures2 · Fn, FnMut and FnOnce
//
// 🟦 C#    void Repeat(int times, Action action) { ... }    // any lambda will do
//          string RunOnce(Func<string> f) => f();
// 🦀 Rust  The bound says what the closure is allowed to do with its captures:
//          fn repeat(times: usize, f: impl FnMut())         // may change captured state
//          fn run_once(f: impl FnOnce() -> String)          // may give captured values away
//
// The compiler works out which traits each closure implements:
//   || println!("{name}")    reads `name`            -> Fn  (and so also FnMut and FnOnce)
//   || total += 2            changes `total`         -> FnMut (and FnOnce)
//   move || name             hands the String back   -> FnOnce only: after one call it's gone
// A function should ask for the *least* it needs: FnOnce accepts every closure,
// Fn accepts the fewest.
//
// ✅ Make it compile by fixing the two bounds (not the callers), and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Calls `f` once and returns its result.
pub fn run_once<F: Fn() -> String>(f: F) -> String {
    f()
}

/// Calls `f` the given number of times.
pub fn repeat<F: Fn()>(times: usize, f: F) {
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
