// basics2 · Everything is an expression (and nothing converts silently)
//
// 🟦 C#    long Area(int w, int h) => w * h;     // int silently widens to long
//          string Sign(int n) => n < 0 ? "negative" : n == 0 ? "zero" : "positive";
// 🦀 Rust  fn area(w: u32, h: u32) -> u64 { u64::from(w) * u64::from(h) }
//          fn sign(n: i32) -> &'static str { if n < 0 { "negative" } else { ... } }
//
// Two things to learn here:
//  1. Rust never converts numbers implicitly. Use `u64::from(x)` (lossless) or
//     `x as u64` (a cast, which can truncate when going to a smaller type).
//  2. `if`, `match` and blocks are expressions. The last expression of a function
//     body, *without a semicolon*, is the return value. Add a `;` and it becomes
//     a statement that evaluates to `()`, Rust's `void`.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Area in square metres. Warehouses can be big, so the result is a u64.
pub fn area(width: u32, height: u32) -> u64 {
    width * height
}

/// "negative", "zero" or "positive".
pub fn sign(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    };
}

/// Average of the values, rounded toward zero. An empty slice averages to 0.
/// Sums in an i64 so that big values can't overflow.
pub fn average(values: &[i32]) -> i32 {
    if values.is_empty() {
        return 0;
    }
    let mut sum: i64 = 0;
    for v in values {
        sum += v;
    }
    sum / values.len()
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
