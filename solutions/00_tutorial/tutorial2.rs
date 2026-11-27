// tutorial2 · Your first compiler error (reference solution)

/// Builds the welcome message for a player.
pub fn welcome(name: &str) -> String {
    format!("Welcome, {}!", name)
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
