// smart1 · Box: one value on the heap (reference solution)

/// A tiny calculator expression, like (2 + (3 * 4)).
#[derive(Debug)]
pub enum Expr {
    Number(f64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

pub fn num(value: f64) -> Expr {
    Expr::Number(value)
}

pub fn add(left: Expr, right: Expr) -> Expr {
    Expr::Add(Box::new(left), Box::new(right))
}

pub fn mul(left: Expr, right: Expr) -> Expr {
    Expr::Mul(Box::new(left), Box::new(right))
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
        match self {
            Expr::Number(value) => value.to_string(),
            Expr::Add(left, right) => format!("({} + {})", left.render(), right.render()),
            Expr::Mul(left, right) => format!("({} * {})", left.render(), right.render()),
        }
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
