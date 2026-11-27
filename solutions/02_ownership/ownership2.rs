// ownership2 · Mutable borrows (reference solution)

pub fn add_greeting(names: &mut Vec<String>) {
    names.push(String::from("Ferris"));
}

pub fn guest_list() -> Vec<String> {
    let mut names = vec![String::from("Ada"), String::from("Grace")];
    add_greeting(&mut names);
    names
}

/// Adds `name` to the list, logs who was first, and returns the new length.
pub fn add_and_count(names: &mut Vec<String>, name: &str) -> usize {
    // An owned copy doesn't borrow the Vec, so pushing is allowed afterwards.
    let first = names[0].clone();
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
