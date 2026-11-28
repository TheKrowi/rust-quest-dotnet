// closures1 · Lambdas, Rust style (reference solution)

/// Calls `f` on `x`, then calls `f` on the result.
pub fn apply_twice<F>(f: F, x: i32) -> i32
where
    F: Fn(i32) -> i32,
{
    f(f(x))
}

/// Returns a closure that adds `n` to its argument.
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

/// Counts clicks with a closure that changes a captured counter.
pub fn count_clicks(clicks: u32) -> u32 {
    let mut count = 0;
    let mut click = || count += 1;
    for _ in 0..clicks {
        click();
    }
    count
}

fn main() {
    let add_five = make_adder(5);
    println!("{}", add_five(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_twice() {
        assert_eq!(apply_twice(|x| x * 3, 2), 18);
        assert_eq!(apply_twice(|x| x - 1, 0), -2);
    }

    #[test]
    fn makes_adders() {
        let add_five = make_adder(5);
        assert_eq!(add_five(10), 15);
        assert_eq!(make_adder(-1)(1), 0);
    }

    #[test]
    fn counts() {
        assert_eq!(count_clicks(3), 3);
        assert_eq!(count_clicks(0), 0);
    }
}
