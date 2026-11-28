// tutorial4 · Your first debugging session (reference solution)

/// The average of the valid ratings (1 to 5). Invalid ratings are ignored.
pub fn average_rating(ratings: &[u32]) -> f64 {
    let mut total = 0;
    let mut count = 0;
    for &rating in ratings {
        if (1..=5).contains(&rating) {
            total += rating;
            count += 1;
        }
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
