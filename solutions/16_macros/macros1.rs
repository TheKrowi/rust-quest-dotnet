// macros1 · Macros you already use (reference solution)

/// "Ada scored 42 points"
pub fn score_line(name: &str, score: u32) -> String {
    format!("{} scored {} points", name, score)
}

/// A rows x cols grid filled with '.'
pub fn empty_grid(rows: usize, cols: usize) -> Vec<Vec<char>> {
    vec![vec!['.'; cols]; rows]
}

/// Is this a (lowercase, English) vowel?
pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')
}

/// A leaderboard row: the name left-aligned in 8 characters, the score right-aligned in 4.
/// ("Ada", 42) -> "Ada       42"
pub fn leaderboard_row(name: &str, score: u32) -> String {
    format!("{name:<8}{score:>4}")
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
