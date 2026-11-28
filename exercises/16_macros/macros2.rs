// macros2 · Writing macros with macro_rules!
//
// 🟦 C#    new Dictionary<string, int> { ["a"] = 1, ["b"] = 2 }   // collection initializer syntax
//          Source generators write code at compile time, in separate C# projects.
// 🦀 Rust  macro_rules! hashmap { ... }   // a pattern -> code rule, right in your file
//
// A macro_rules! macro is a list of rules: (pattern) => { code }. Patterns match
// pieces of Rust syntax and bind them to names:
//   $x:expr     an expression        $name:ident   an identifier
//   $t:ty       a type               $l:literal    a literal
// Repetition: $( ... ),*  matches zero or more, separated by commas
//             $( ... ),+  matches one or more
// and in the code, $( ... )* repeats it once per match.
//
// Unlike C's #define, a Rust macro works on syntax trees, not text: square!(1 + 2)
// with $x:expr really is (1 + 2) * (1 + 2), never 1 + 2 * 1 + 2.
//
// ✅ Make it compile: extend both macros so the tests' calls match a rule.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::HashMap;

/// hashmap!{ "a" => 1, "b" => 2 } builds a HashMap.
macro_rules! hashmap {
    ($key:expr => $value:expr) => {{
        let mut map = HashMap::new();
        map.insert($key, $value);
        map
    }};
}

/// max!(a, b, c, ...) is the largest of one or more values.
macro_rules! max {
    ($x:expr) => {
        $x
    };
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
