// tutorial4 · Your first debugging session
//
// Some bugs don't upset the compiler at all: the code runs, but the answer is
// wrong. Then you look inside the program while it runs. Two ways; try both.
//
// WAY 1: PRINT DEBUGGING WITH dbg!   (Rust's Debug.WriteLine)
//   Put this line inside the `for` loop below, and save:
//       dbg!(rating, total, count);
//   The game runs the test again. Open "Full compiler & test output" in the game
//   (or look at the terminal): every dbg! prints its file, line, and each value,
//   like:  [00_tutorial\tutorial4.rs:..] rating = 0
//   Remove the dbg! line when you're done: it's a temporary tool.
//
// WAY 2: THE VS CODE DEBUGGER   (like F5 in Visual Studio)
//   This needs the CodeLLDB extension: VS Code recommends it for this project
//   (bottom-right popup, or Extensions → "CodeLLDB" → Install).
//   a. Click in the margin left of the line `count += 1;` (or put the cursor on
//      it and press F9). A red dot appears: that's a breakpoint.
//   b. Click "Debug" in the small grey text just above `fn finds_the_average`
//      at the bottom of this file. Or press F5 and choose
//      "Debug the current exercise's tests".
//   c. The program stops at your breakpoint. The VARIABLES panel on the left
//      shows rating, total and count. Press F10 to run the next line, F5 to
//      continue to the next stop, Shift+F5 to stop debugging.
//   (Ctrl+Shift+B runs this exercise's tests without the debugger.)
//
// YOUR TASK
//   average_rating should ignore invalid ratings (anything outside 1 to 5).
//   Its answer is too low. Find out why with dbg! or the debugger, fix it, save.
//   Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// The average of the valid ratings (1 to 5). Invalid ratings are ignored.
pub fn average_rating(ratings: &[u32]) -> f64 {
    let mut total = 0;
    let mut count = 0;
    for &rating in ratings {
        if (1..=5).contains(&rating) {
            total += rating;
        }
        count += 1;
    }
    total as f64 / count as f64
}

fn main() {
    println!("{}", average_rating(&[5, 4, 0, 9, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_average() {
        assert_eq!(average_rating(&[2, 4]), 3.0);
    }

    #[test]
    fn ignores_invalid_ratings() {
        assert_eq!(average_rating(&[5, 4, 0, 9, 3]), 4.0);
    }
}
