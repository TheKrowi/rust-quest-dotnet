// basics1 · Immutable by default
//
// 🟦 C#    var total = 0;
//          total += i;           // locals are mutable unless you opt out
// 🦀 Rust  let mut total = 0;
//          total += i;           // `let` alone is immutable; `mut` opts in
//
// Rust flips C#'s default: a binding can't change unless you say so. When the
// compiler knows what can't change, it can prove a lot more about your code.
// That pays off big time in the ownership chapter.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Adds up 1 + 2 + ... + n.
pub fn sum_to(n: u32) -> u32 {
    let total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

/// Counts down from `start` and returns how many steps it took to reach 0.
pub fn countdown_steps(start: u32) -> u32 {
    let remaining = start;
    let steps = 0;
    while remaining > 0 {
        remaining -= 1;
        steps += 1;
    }
    steps
}

fn main() {
    // Playground: cargo run -q --manifest-path exercises/Cargo.toml --bin basics1
    println!("1 + 2 + ... + 10 = {}", sum_to(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(4), 10);
        assert_eq!(sum_to(100), 5050);
    }

    #[test]
    fn counts_down() {
        assert_eq!(countdown_steps(0), 0);
        assert_eq!(countdown_steps(7), 7);
    }
}
