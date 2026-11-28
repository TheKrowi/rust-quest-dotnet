// testing1 · Assertions and should_panic (reference solution)

/// Splits a bill evenly, in whole cents (rounding down). Panics for 0 people.
pub fn split_bill(total_cents: u32, people: u32) -> u32 {
    assert!(people > 0, "cannot split a bill between 0 people");
    total_cents / people
}

fn main() {
    println!("{} cents each", split_bill(1000, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_evenly() {
        assert_eq!(split_bill(900, 3), 300);
    }

    #[test]
    fn rounds_down() {
        // A third of 1000 cents is 333.33... and integer division rounds down.
        assert_eq!(split_bill(1000, 3), 333, "a third of 1000 cents");
    }

    #[test]
    #[should_panic(expected = "0 people")]
    fn refuses_zero_people() {
        split_bill(1000, 0);
    }
}
