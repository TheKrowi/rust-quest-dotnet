// macros1 · Macros you already use
//
// 🟦 C#    string.Format("{0} scored {1} points", name);   // compiles, FormatException at RUNTIME
//          nameof(score)                                    // compile-time magic
// 🦀 Rust  format!("{} scored {} points", name)             // COMPILE error: 2 placeholders, 1 argument
//
// The `!` marks a macro: code that runs at compile time and writes code for you.
// You've used them since exercise 1: println!, format!, vec!, assert_eq!, todo!.
// Because format! is a macro, the compiler checks the format string against the
// arguments, so the C# runtime FormatException can't happen in Rust.
//
// A few you'll use a lot:
//   vec![1, 2, 3]  vec![0; 5]              a Vec (five zeros)
//   matches!(value, Pattern)               a match that returns true/false
//   format!("{name:>8}")                   right-align in 8 characters ({:<8} left, {:^8} center)
//   dbg!(expr)  todo!()  unreachable!()    debugging and placeholders
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// "Ada scored 42 points"
pub fn score_line(name: &str, score: u32) -> String {
    format!("{} scored {} points", name)
}

/// A rows x cols grid filled with '.'
pub fn empty_grid(rows: usize, cols: usize) -> Vec<Vec<char>> {
    vec![vec!['.'; cols]; rows]
}

/// Is this a (lowercase, English) vowel?
pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e')
}

/// A leaderboard row: the name left-aligned in 8 characters, the score right-aligned in 4.
/// ("Ada", 42) -> "Ada       42"
pub fn leaderboard_row(name: &str, score: u32) -> String {
    format!("{name} {score}")
}

fn main() {
    println!("{}", score_line("Ada", 42));
    println!("[{}]", leaderboard_row("Ferris", 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_scores() {
        assert_eq!(score_line("Ada", 42), "Ada scored 42 points");
    }

    #[test]
    fn builds_grids() {
        let grid = empty_grid(2, 3);
        assert_eq!(grid, vec![vec!['.', '.', '.'], vec!['.', '.', '.']]);
    }

    #[test]
    fn spots_vowels() {
        let vowels: String = "rustacean".chars().filter(|&c| is_vowel(c)).collect();
        assert_eq!(vowels, "uaea");
        assert!(is_vowel('o') && is_vowel('i') && !is_vowel('y'));
    }

    #[test]
    fn aligns_columns() {
        assert_eq!(leaderboard_row("Ada", 42), "Ada       42");
        assert_eq!(leaderboard_row("Ferris", 1337), "Ferris  1337");
    }
}
