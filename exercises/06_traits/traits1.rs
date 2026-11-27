// traits1 · Interfaces are traits
//
// 🟦 C#    interface IDescribe {
//              string Name();
//              string Describe() => $"I am {Name()}";   // default interface method (C# 8)
//          }
//          class Robot : IDescribe { ... }
// 🦀 Rust  trait Describe { fn name(&self) -> String; fn describe(&self) -> String { ... } }
//          impl Describe for Robot { ... }
//
// Two differences worth knowing:
//   - Implementations live in their own `impl Trait for Type` block, not on the
//     class declaration. You can even implement your trait for types you didn't
//     write (String, i32, Vec<T>...).
//   - Two ways to use a trait:
//       fn f<T: Describe>(x: &T)        static dispatch: like a generic with a
//                                       constraint; compiled per type, zero cost
//       fn f(x: &dyn Describe)          dynamic dispatch: like an interface reference
//       Vec<Box<dyn Describe>>          like a List<IDescribe>
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub trait Describe {
    fn name(&self) -> String;

    // TODO: add a default method `describe(&self) -> String` that returns "I am <name>"
}

pub struct Robot {
    pub id: u32,
}

pub struct Cat;

// TODO: implement Describe for Robot. Its name is "robot #<id>".

// TODO: implement Describe for Cat. Its name is "cat", and it overrides
//       describe to return "Meow. I am cat".

/// Static dispatch: one copy of this function per concrete type.
pub fn shout<T: Describe>(thing: &T) -> String {
    thing.describe().to_uppercase()
}

/// Dynamic dispatch: works with any mix of types, like a List<IDescribe>.
pub fn introduce_all(things: &[Box<dyn Describe>]) -> Vec<String> {
    things.iter().map(|thing| thing.describe()).collect()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robots_use_the_default() {
        assert_eq!(Robot { id: 7 }.describe(), "I am robot #7");
    }

    #[test]
    fn cats_override_it() {
        assert_eq!(Cat.describe(), "Meow. I am cat");
        assert_eq!(shout(&Cat), "MEOW. I AM CAT");
    }

    #[test]
    fn mixed_collections() {
        let things: Vec<Box<dyn Describe>> = vec![Box::new(Robot { id: 1 }), Box::new(Cat)];
        assert_eq!(introduce_all(&things), vec!["I am robot #1", "Meow. I am cat"]);
    }
}
