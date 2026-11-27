// basics1 · Immutable by default (reference solution)

/// Adds up 1 + 2 + ... + n.
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

/// Counts down from `start` and returns how many steps it took to reach 0.
pub fn countdown_steps(start: u32) -> u32 {
    let mut remaining = start;
    let mut steps = 0;
    while remaining > 0 {
        remaining -= 1;
        steps += 1;
    }
    steps
}

fn main() {
    println!("1 + 2 + ... + 10 = {}", sum_to(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(4), 10);
        assert_eq!(sum_to(100), 5050);
    }

    #[test]
    fn counts_down() {
        assert_eq!(countdown_steps(0), 0);
        assert_eq!(countdown_steps(7), 7);
    }
}
