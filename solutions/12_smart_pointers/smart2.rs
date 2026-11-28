// smart2 · Rc: shared ownership (reference solution)

use std::rc::Rc;

#[derive(Debug)]
pub struct Person {
    pub name: String,
}

pub struct Team {
    pub name: String,
    pub members: Vec<Rc<Person>>,
}

/// Ada is in both teams.
pub fn build_teams() -> (Team, Team) {
    let ada = Rc::new(Person { name: String::from("Ada") });
    let grace = Rc::new(Person { name: String::from("Grace") });
    let core = Team {
        name: String::from("Core"),
        members: vec![Rc::clone(&ada), grace],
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
