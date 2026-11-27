// tutorial1 · Your first save
//
// 👋 Welcome! This first exercise teaches you how the game works.
// You don't need to know any Rust: you only have to change one word.
//
// HOW EVERY EXERCISE WORKS
//   1. Every time you save this file, the game compiles it and runs its tests.
//   2. Right now a test fails, so the game says "Not passing yet".
//   3. You change the code and press Ctrl+S. The game checks again by itself.
//   4. When everything passes, you delete the line "// I AM NOT DONE" (a bit
//      further down in this file) and save once more. That's how you say
//      "I'm done", and you get your XP.
//
// YOUR TASK
//   The function `greeting` below returns "Hello, World!", but the test at the
//   very bottom of this file expects "Hello, Ferris!". (Ferris is the crab, Rust's mascot.)
//   → Change World into Ferris (keep the quotes and the !) and press Ctrl+S.
//
// WHAT A FAILING TEST LOOKS LIKE
//   Before you fix it, the game shows something like this:
//       assertion `left == right` failed
//         left: "Hello, World!"      ← what your code returned
//        right: "Hello, Ferris!"     ← what the test expected
//
// FOR C# DEVELOPERS
//   The #[test] functions at the bottom are like xUnit [Fact]s, and
//   assert_eq!(actual, expected) is Assert.Equal(expected, actual) the other way round.

// I AM NOT DONE

/// Returns the greeting shown to new players.
pub fn greeting() -> String {
    String::from("Hello, World!")
}

fn main() {
    println!("{}", greeting());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_ferris() {
        assert_eq!(greeting(), "Hello, Ferris!");
    }
}
