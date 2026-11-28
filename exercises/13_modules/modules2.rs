// modules2 · Paths, use and super
//
// 🟦 C#    using static System.Math;          // bring names into scope
//          Shapes.Circle.Area(1.0);            // or use the full name
// 🦀 Rust  use std::f64::consts::PI;          // bring a name into scope (per module!)
//          shapes::circle::area(1.0);          // or write the path
//
// Paths in Rust:
//   shapes::circle::area     relative to the current module
//   crate::shapes::circle    absolute, from the root of your crate
//   super::circle            the parent module (like ".." in a folder path)
//   self::helper             this module
// A `use` only applies to the module it's written in, so every `mod` block
// needs its own `use` lines. (C#'s `using` applies to the whole file.)
//
// ✅ Make it compile by fixing the paths (add `use` lines or write full paths).
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

mod shapes {
    pub mod circle {
        pub fn area(radius: f64) -> f64 {
            PI * radius * radius
        }

        pub fn describe(radius: f64) -> String {
            format!("circle of area {:.1}", area(radius))
        }
    }

    pub mod square {
        pub fn area(side: f64) -> f64 {
            side * side
        }

        /// Is this square bigger than that circle?
        pub fn beats_circle(side: f64, radius: f64) -> bool {
            area(side) > circle::area(radius)
        }
    }
}

/// The area of a circle plus the area of a square.
pub fn total_area(radius: f64, side: f64) -> f64 {
    area(radius) + area(side)
}

fn main() {
    println!("{}", shapes::circle::describe(1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_areas() {
        let total = total_area(1.0, 2.0);
        assert!((total - (std::f64::consts::PI + 4.0)).abs() < 1e-9);
    }

    #[test]
    fn compares_shapes() {
        assert!(shapes::square::beats_circle(2.0, 1.0));
        assert!(!shapes::square::beats_circle(1.0, 1.0));
    }

    #[test]
    fn describes() {
        assert_eq!(shapes::circle::describe(1.0), "circle of area 3.1");
    }
}
