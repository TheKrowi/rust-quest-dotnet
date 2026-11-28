// modules2 · Paths, use and super (reference solution)

mod shapes {
    pub mod circle {
        use std::f64::consts::PI;

        pub fn area(radius: f64) -> f64 {
            PI * radius * radius
        }

        pub fn describe(radius: f64) -> String {
            format!("circle of area {:.1}", area(radius))
        }
    }

    pub mod square {
        use super::circle;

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
    shapes::circle::area(radius) + shapes::square::area(side)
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
