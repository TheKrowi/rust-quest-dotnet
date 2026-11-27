// types2 · Enums that carry data
//
// 🟦 C#    abstract record Shape;
//          record Circle(double Radius) : Shape;
//          record Rectangle(double Width, double Height) : Shape;
//          double Area(Shape s) => s switch { Circle c => ..., Rectangle r => ..., _ => throw ... };
// 🦀 Rust  enum Shape { Circle { radius: f64 }, Rectangle { width: f64, height: f64 } }
//
// C# enums are named integers. Rust enums are *discriminated unions*: each
// variant can carry its own data. That's the feature C# developers have been
// asking for since 2017.
//
// A `match` must be exhaustive. Where C# only warns about a missing case (and
// you add `_ => throw`), Rust refuses to compile. Add a variant to an enum and
// the compiler gives you a to-do list of every match you need to update.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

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
        }
    }

    /// "circle", "rectangle" or "triangle".
    pub fn name(&self) -> &'static str {
        todo!()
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
