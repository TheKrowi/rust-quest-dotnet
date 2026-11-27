// traits3 · 👹 BOSS: Vector Math
//
// 🟦 C#    public static Vector2 operator +(Vector2 a, Vector2 b) => ...;
//          public static implicit operator Vector2((double, double) t) => ...;
//          vectors.Aggregate(Vector2.Zero, (acc, v) => acc + v);
// 🦀 Rust  Every operator and conversion is a trait you implement:
//            a + b           impl Add for Vector2
//            v * 2.0         impl Mul<f64> for Vector2
//            (3.0, 4.0).into() / Vector2::from((3.0, 4.0))
//                            impl From<(f64, f64)> for Vector2  (you get Into for free)
//            Vector2::default()  #[derive(Default)]
//            iter.sum()      impl Sum for Vector2
//
// Implement all of them, plus `length`.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::iter::Sum;
use std::ops::{Add, Mul};

// Copy: Vector2 is small, so it's copied like an int instead of being moved.
// (Like a C# struct, as opposed to a class.)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

impl Vector2 {
    pub fn new(x: f64, y: f64) -> Self {
        Vector2 { x, y }
    }

    pub fn length(&self) -> f64 {
        todo!()
    }
}

// TODO: Default, Add, Mul<f64>, From<(f64, f64)>, Sum

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_and_scales() {
        let a = Vector2::new(1.0, 2.0);
        let b = Vector2::new(3.0, 4.0);
        assert_eq!(a + b, Vector2::new(4.0, 6.0));
        assert_eq!(b * 2.0, Vector2::new(6.0, 8.0));
    }

    #[test]
    fn converts_from_tuples() {
        let v: Vector2 = (3.0, 4.0).into();
        assert_eq!(v, Vector2::new(3.0, 4.0));
        assert_eq!(Vector2::from((0.5, -1.0)), Vector2::new(0.5, -1.0));
    }

    #[test]
    fn has_a_default_and_a_length() {
        assert_eq!(Vector2::default(), Vector2::new(0.0, 0.0));
        assert_eq!(Vector2::new(3.0, 4.0).length(), 5.0);
    }

    #[test]
    fn sums() {
        let a = Vector2::new(1.0, 2.0);
        let b = Vector2::new(3.0, 4.0);
        let total: Vector2 = vec![a, b, a].into_iter().sum();
        assert_eq!(total, Vector2::new(5.0, 8.0));
        let nothing: Vector2 = Vec::<Vector2>::new().into_iter().sum();
        assert_eq!(nothing, Vector2::default());
    }
}
