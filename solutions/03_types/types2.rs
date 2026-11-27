// types2 · Enums that carry data (reference solution)

use std::f64::consts::PI;

#[derive(Debug)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    pub fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => PI * radius * radius,
            Shape::Rectangle { width, height } => width * height,
            Shape::Triangle { base, height } => 0.5 * base * height,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Shape::Circle { .. } => "circle",
            Shape::Rectangle { .. } => "rectangle",
            Shape::Triangle { .. } => "triangle",
        }
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn areas() {
        assert!(close(Shape::Circle { radius: 1.0 }.area(), PI));
        assert!(close(Shape::Rectangle { width: 2.0, height: 3.5 }.area(), 7.0));
        assert!(close(Shape::Triangle { base: 4.0, height: 3.0 }.area(), 6.0));
    }

    #[test]
    fn names() {
        assert_eq!(Shape::Circle { radius: 1.0 }.name(), "circle");
        assert_eq!(Shape::Rectangle { width: 1.0, height: 1.0 }.name(), "rectangle");
        assert_eq!(Shape::Triangle { base: 1.0, height: 1.0 }.name(), "triangle");
    }
}
