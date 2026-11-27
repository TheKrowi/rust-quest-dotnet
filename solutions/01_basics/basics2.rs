// basics2 · Everything is an expression (reference solution)

/// Area in square metres. Warehouses can be big, so the result is a u64.
pub fn area(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

/// "negative", "zero" or "positive".
pub fn sign(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

/// Average of the values, rounded toward zero. An empty slice averages to 0.
/// Sums in an i64 so that big values can't overflow.
pub fn average(values: &[i32]) -> i32 {
    if values.is_empty() {
        return 0;
    }
    let mut sum: i64 = 0;
    for v in values {
        sum += i64::from(*v);
    }
    (sum / values.len() as i64) as i32
}

fn main() {
    println!("A 2 x 3 room is {} m²", area(2, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn big_areas_do_not_overflow() {
        assert_eq!(area(3, 4), 12);
        assert_eq!(area(100_000, 100_000), 10_000_000_000);
    }

    #[test]
    fn signs() {
        assert_eq!(sign(-5), "negative");
        assert_eq!(sign(0), "zero");
        assert_eq!(sign(42), "positive");
    }

    #[test]
    fn averages() {
        assert_eq!(average(&[]), 0);
        assert_eq!(average(&[1, 2, 4]), 2);
        assert_eq!(average(&[i32::MAX, i32::MAX]), i32::MAX);
    }
}
