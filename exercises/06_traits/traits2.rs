// traits2 · Generic constraints
//
// 🟦 C#    T Largest<T>(IReadOnlyList<T> items) where T : IComparable<T>
//          public override string ToString() => $"{Celsius:F1}°C";
// 🦀 Rust  fn largest<T: PartialOrd>(items: &[T]) -> Option<&T>
//          impl fmt::Display for Temperature { ... }
//
// In C#, `>` on a generic T doesn't compile without a constraint, and it's the
// same in Rust. Operators come from traits: `>` and `<` from PartialOrd, `==`
// from PartialEq, `+` from Add. Constrain T with the trait you need.
//
// ToString in Rust: implement `Display`, and you get `.to_string()`, `{}` in
// format!/println! and more for free.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::fmt;

/// The largest item, or None for an empty slice. On a tie, the first one wins.
pub fn largest<T>(items: &[T]) -> Option<&T> {
    let mut largest = items.first()?;
    for item in items {
        if item > largest {
            largest = item;
        }
    }
    Some(largest)
}

pub struct Temperature {
    pub celsius: f64,
}

// TODO: implement fmt::Display for Temperature so it prints as "21.5°C"
//       (always one decimal).

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_numbers() {
        assert_eq!(largest(&[3, 9, 2]), Some(&9));
        assert_eq!(largest::<i32>(&[]), None);
    }

    #[test]
    fn largest_strings_and_floats() {
        assert_eq!(largest(&["pear", "apple", "fig"]), Some(&"pear"));
        // f64 is PartialOrd but not Ord (NaN isn't comparable), so a PartialOrd bound is the right choice.
        assert_eq!(largest(&[1.5, -2.0, 9.25]), Some(&9.25));
    }

    #[test]
    fn displays_temperatures() {
        assert_eq!(Temperature { celsius: 21.5 }.to_string(), "21.5°C");
        assert_eq!(format!("{}", Temperature { celsius: -3.0 }), "-3.0°C");
    }
}
