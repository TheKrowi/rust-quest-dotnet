// traits2 · Generic constraints (reference solution)

use std::fmt;

pub fn largest<T: PartialOrd>(items: &[T]) -> Option<&T> {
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

impl fmt::Display for Temperature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.celsius)
    }
}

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
