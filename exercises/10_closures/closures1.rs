// closures1 · Lambdas, Rust style
//
// 🟦 C#    Func<int, int> triple = x => x * 3;
//          int ApplyTwice(Func<int, int> f, int x) => f(f(x));
// 🦀 Rust  let triple = |x| x * 3;
//          fn apply_twice(f: impl Fn(i32) -> i32, x: i32) -> i32 { f(f(x)) }
//
// A closure is written |arguments| body. Every closure has its own unique type,
// so a function that accepts one is generic over it, with a trait bound that
// says how it may be called:
//   Fn(i32) -> i32       only reads what it captured (call it as often as you like)
//   FnMut(i32) -> i32    changes what it captured (the closure variable needs `mut`)
//   FnOnce() -> String   gives away what it captured (can only be called once)
//
// And like threads, a closure that outlives the function it was made in can't
// borrow that function's variables: `move |x| ...` makes it take its own copy.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Calls `f` on `x`, then calls `f` on the result.
pub fn apply_twice<F>(f: F, x: i32) -> i32 {
    f(f(x))
}

/// Returns a closure that adds `n` to its argument. C#: Func<int, int> MakeAdder(int n) => x => x + n;
pub fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    |x| x + n
}

/// Counts clicks with a closure that changes a captured counter.
pub fn count_clicks(clicks: u32) -> u32 {
    let mut count = 0;
    let click = || count += 1;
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
