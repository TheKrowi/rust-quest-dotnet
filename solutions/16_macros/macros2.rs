// macros2 · Writing macros with macro_rules! (reference solution)

use std::collections::HashMap;

/// hashmap!{ "a" => 1, "b" => 2 } builds a HashMap.
macro_rules! hashmap {
    ($($key:expr => $value:expr),* $(,)?) => {{
        let mut map = HashMap::new();
        $( map.insert($key, $value); )*
        map
    }};
}

/// max!(a, b, c, ...) is the largest of one or more values.
macro_rules! max {
    ($x:expr) => {
        $x
    };
    ($x:expr, $($rest:expr),+) => {{
        let first = $x;
        let rest = max!($($rest),+);
        if first > rest { first } else { rest }
    }};
}

pub fn prices() -> HashMap<&'static str, u32> {
    hashmap! { "coffee" => 300, "tea" => 250, "cake" => 450 }
}

pub fn highest_score() -> i32 {
    max!(12, 99, 37, 4)
}

fn main() {
    println!("{:?} {}", prices(), highest_score());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_maps() {
        let prices = prices();
        assert_eq!(prices.len(), 3);
        assert_eq!(prices["cake"], 450);
        let single = hashmap! { 1 => "one" };
        assert_eq!(single[&1], "one");
    }

    #[test]
    fn finds_the_maximum() {
        assert_eq!(highest_score(), 99);
        assert_eq!(max!(5), 5);
        assert_eq!(max!(1.5, -2.0), 1.5);
    }
}
