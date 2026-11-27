// tutorial3 · The Gatekeeper (reference solution)

/// The score of a player: every win is worth 3 points, every loss costs 1 point.
pub fn score(wins: i32, losses: i32) -> i32 {
    let points = wins * 3 - losses;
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
