// traits3 · Vector Math (reference solution)

use std::iter::Sum;
use std::ops::{Add, Mul};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

impl Vector2 {
    pub fn new(x: f64, y: f64) -> Self {
        Vector2 { x, y }
    }

    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }
}

impl Add for Vector2 {
    type Output = Vector2;

    fn add(self, other: Vector2) -> Vector2 {
        Vector2::new(self.x + other.x, self.y + other.y)
    }
}

impl Mul<f64> for Vector2 {
    type Output = Vector2;

    fn mul(self, factor: f64) -> Vector2 {
        Vector2::new(self.x * factor, self.y * factor)
    }
}

impl From<(f64, f64)> for Vector2 {
    fn from((x, y): (f64, f64)) -> Self {
        Vector2 { x, y }
    }
}

impl Sum for Vector2 {
    fn sum<I: Iterator<Item = Vector2>>(iter: I) -> Self {
        iter.fold(Vector2::default(), |total, v| total + v)
    }
}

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
