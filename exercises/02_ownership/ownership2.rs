// ownership2 · Mutable borrows
//
// 🟦 C#    void AddGreeting(List<string> names) => names.Add("Ferris");
//          foreach (var n in names) names.Add(n);  // 💥 InvalidOperationException at RUNTIME
// 🦀 Rust  fn add_greeting(names: &mut Vec<String>) { names.push(...) }
//          // and the "modify while someone is looking" bug is a COMPILE error
//
// The one rule behind the borrow checker:
//   at any moment you may have EITHER many shared borrows (&T)
//   OR exactly one mutable borrow (&mut T), never both.
//
// That rule is why Rust has no "Collection was modified" exceptions, no
// iterator invalidation and no data races. Mutation is always explicit: the
// binding needs `mut`, and the borrow needs `&mut`, at the call site too.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub fn add_greeting(names: Vec<String>) {
    names.push(String::from("Ferris"));
}

pub fn guest_list() -> Vec<String> {
    let names = vec![String::from("Ada"), String::from("Grace")];
    add_greeting(names);
    names
}

/// Adds `name` to the list, logs who was first, and returns the new length.
pub fn add_and_count(names: &mut Vec<String>, name: &str) -> usize {
    let first = &names[0];
    names.push(name.to_string());
    println!("first is still {first}");
    names.len()
}

fn main() {
    println!("{:?}", guest_list());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_ferris() {
        assert_eq!(guest_list(), vec!["Ada", "Grace", "Ferris"]);
    }

    #[test]
    fn counts() {
        let mut names = vec![String::from("Ada")];
        assert_eq!(add_and_count(&mut names, "Bob"), 2);
        assert_eq!(names, vec!["Ada", "Bob"]);
    }
}
