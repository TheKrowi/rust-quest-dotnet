// traits1 · Interfaces are traits (reference solution)

pub trait Describe {
    fn name(&self) -> String;

    fn describe(&self) -> String {
        format!("I am {}", self.name())
    }
}

pub struct Robot {
    pub id: u32,
}

pub struct Cat;

impl Describe for Robot {
    fn name(&self) -> String {
        format!("robot #{}", self.id)
    }
}

impl Describe for Cat {
    fn name(&self) -> String {
        String::from("cat")
    }

    fn describe(&self) -> String {
        format!("Meow. I am {}", self.name())
    }
}

pub fn shout<T: Describe>(thing: &T) -> String {
    thing.describe().to_uppercase()
}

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
