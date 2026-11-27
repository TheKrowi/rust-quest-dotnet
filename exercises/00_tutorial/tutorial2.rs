// tutorial2 · Your first compiler error
//
// Before Rust runs anything, the compiler checks your whole program, just like
// `dotnet build`. If it finds a mistake, nothing runs at all: you get a
// compiler error instead of test results.
//
// HOW TO READ A COMPILER ERROR
// This file has one mistake. The game shows the compiler's message, which
// looks like this (the arrows on the right are added to explain it):
//
//   error[E0425]: cannot find value `nmae` in this scope   ← 1. WHAT is wrong
//     --> 00_tutorial\tutorial2.rs:40:29                 ← 2. WHERE: line 40, column 29
//      |
//   40 |     format!("Welcome, {}!", nmae)                 ← 3. the line itself; the ^^^^
//      |                             ^^^^ not found          below it mark the exact spot
//      |
//   help: a local variable with a similar name exists     ← 4. the compiler's suggestion:
//      |
//   40 -     format!("Welcome, {}!", nmae)                 ←    "-" means: remove this...
//   40 +     format!("Welcome, {}!", name)                 ←    "+" means: ...write this instead
//
// Rust's compiler is famous for its helpful messages. Most of the time, the
// "help:" part tells you exactly what to change, so always read it. The game's
// "What's wrong" box also translates every error into plain English.
//
// YOUR TASK
//   Fix the typo the compiler points at and save.
//   Then: the tests pass → delete the "I AM NOT DONE" line → save → XP!
//
// IN VS CODE
//   With the rust-analyzer extension installed, VS Code puts a red squiggle
//   under the mistake. Hover over it to read the same message, or open the
//   Problems panel with Ctrl+Shift+M. (The first time, rust-analyzer needs a
//   minute to start: watch the status bar at the bottom of the window.)

// I AM NOT DONE

/// Builds the welcome message for a player.
pub fn welcome(name: &str) -> String {
    format!("Welcome, {}!", nmae)
}

fn main() {
    println!("{}", welcome("Ada"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn welcomes_players() {
        assert_eq!(welcome("Ada"), "Welcome, Ada!");
        assert_eq!(welcome("Linus"), "Welcome, Linus!");
    }
}
