// tutorial1 · Your first save (reference solution)

/// Returns the greeting shown to new players.
pub fn greeting() -> String {
    String::from("Hello, Ferris!")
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
