// smart1 · Box: one value on the heap
//
// 🟦 C#    class Expr { public Expr Left; public Expr Right; }   // fields are references
// 🦀 Rust  enum Expr { Add(Box<Expr>, Box<Expr>), ... }
//
// In C#, every class instance lives on the heap and a field just holds a
// reference to it. In Rust, values are stored inline by default: an Expr that
// directly contains two Exprs would contain four, then eight... an infinitely
// large type. The fix is a pointer: Box<T> owns one value on the heap and is
// always the size of a pointer. It's freed automatically when the Box goes away.
// No GC needed: it has exactly one owner.
//
// Thanks to auto-deref, you can call methods through a Box as if it weren't there:
// `left.eval()` works whether `left` is an Expr or a Box<Expr>.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// A tiny calculator expression, like (2 + (3 * 4)).
#[derive(Debug)]
pub enum Expr {
    Number(f64),
    Add(Expr, Expr),
    Mul(Expr, Expr),
}

pub fn num(value: f64) -> Expr {
    Expr::Number(value)
}

pub fn add(left: Expr, right: Expr) -> Expr {
    Expr::Add(left, right)
}

pub fn mul(left: Expr, right: Expr) -> Expr {
    Expr::Mul(left, right)
}

impl Expr {
    pub fn eval(&self) -> f64 {
        match self {
            Expr::Number(value) => *value,
            Expr::Add(left, right) => left.eval() + right.eval(),
            Expr::Mul(left, right) => left.eval() * right.eval(),
        }
    }

    /// "(2 + (3 * 4))": every Add and Mul in parentheses.
    pub fn render(&self) -> String {
        todo!()
    }
}

fn main() {
    let expr = add(num(2.0), mul(num(3.0), num(4.0)));
    println!("{} = {}", expr.render(), expr.eval());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates() {
        assert_eq!(add(num(2.0), mul(num(3.0), num(4.0))).eval(), 14.0);
        assert_eq!(num(1.5).eval(), 1.5);
    }

    #[test]
    fn renders() {
        assert_eq!(add(num(2.0), mul(num(3.0), num(4.0))).render(), "(2 + (3 * 4))");
        assert_eq!(mul(add(num(1.0), num(1.5)), num(2.0)).render(), "((1 + 1.5) * 2)");
    }
}
