// smart2 · Rc: shared ownership
//
// 🟦 C#    var ada = new Person("Ada");
//          core.Members.Add(ada);
//          docs.Members.Add(ada);         // two lists, one object: the GC sorts it out
// 🦀 Rust  let ada = Rc::new(Person { ... });
//          core.push(Rc::clone(&ada));    // a second owner of the same Person
//          docs.push(ada);
//
// Normally a value has exactly one owner. When several parts of your program
// really need to share one value and there's no obvious single owner, use
// Rc<T> ("reference counted"): every Rc::clone adds an owner (cheap: it copies
// a pointer and increments a counter, it doesn't copy the Person), and the value
// is freed when the last owner goes away. Rc::strong_count shows how many there are.
//
// Rc only gives shared, read-only access. Changing a shared value is the next
// exercise. Rc is also single-threaded; its thread-safe twin is Arc (chapter 9).
//
// ✅ Make it compile and make the tests pass. Ada must be ONE Person in both teams.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::rc::Rc;

#[derive(Debug)]
pub struct Person {
    pub name: String,
}

pub struct Team {
    pub name: String,
    pub members: Vec<Person>,
}

/// Ada is in both teams.
pub fn build_teams() -> (Team, Team) {
    let ada = Person { name: String::from("Ada") };
    let grace = Person { name: String::from("Grace") };
    let core = Team {
        name: String::from("Core"),
        members: vec![ada, grace],
    };
    let docs = Team {
        name: String::from("Docs"),
        members: vec![ada],
    };
    (core, docs)
}

fn main() {
    let (core, docs) = build_teams();
    println!("{} has {} members, {} has {}", core.name, core.members.len(), docs.name, docs.members.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ada_is_one_person_in_two_teams() {
        let (core, docs) = build_teams();
        assert!(Rc::ptr_eq(&core.members[0], &docs.members[0]), "same Person, not a copy");
        assert_eq!(Rc::strong_count(&core.members[0]), 2);
        assert_eq!(docs.members[0].name, "Ada");
    }

    #[test]
    fn grace_has_one_owner() {
        let (core, _docs) = build_teams();
        assert_eq!(core.members[1].name, "Grace");
        assert_eq!(Rc::strong_count(&core.members[1]), 1);
    }
}
