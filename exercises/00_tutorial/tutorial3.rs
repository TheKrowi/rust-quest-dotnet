// tutorial3 · 👹 MINI-BOSS: The Gatekeeper
//
// Real code often has more than one problem, and the compiler doesn't always
// show them all at once. This gate has THREE locks:
//
//   🔒 1. a syntax error: something is missing, so Rust can't read the code properly
//   🔒 2. a typo, like in the previous exercise
//   🔒 3. a wrong answer: the code runs, but a test fails
//
// Locks 1 and 2 show up together. Lock 3 only appears once the code compiles,
// because tests can't run before that.
//
// THE RECIPE (use it for every exercise in this course)
//   1. Read the FIRST error only. Later errors are often caused by the first one.
//   2. Look at the line number and the "help:" part.
//   3. Fix that one thing and save.
//   4. Look at what the game shows now. Repeat until everything passes.
//
// TIPS
//   - Every statement inside a function ends with a semicolon `;`,
//     except the last line, which is the value the function returns.
//     (More about that in chapter 1.)
//   - For the test failure, read the comment above `score`: it says how
//     points are counted. Compare that with what the code does.
//   - In VS Code, put the cursor on a red squiggle and press Ctrl+.
//     Sometimes rust-analyzer can apply the compiler's suggestion for you.
//
// ✅ Open all three locks, then delete the "I AM NOT DONE" line and save.

// I AM NOT DONE

/// The score of a player: every win is worth 3 points, every loss costs 1 point.
pub fn score(wins: i32, losses: i32) -> i32 {
    let points = wins * 3 - loses * 2
    points
}

fn main() {
    println!("2 wins and 1 loss: {} points", score(2, 1));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wins_are_worth_three() {
        assert_eq!(score(4, 0), 12);
    }

    #[test]
    fn losses_cost_one() {
        assert_eq!(score(2, 1), 5);
        assert_eq!(score(0, 3), -3);
    }
}
