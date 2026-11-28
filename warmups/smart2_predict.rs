use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("crab"));
    let b = Rc::clone(&a);
    {
        let c = Rc::clone(&a);
        println!("{}", Rc::strong_count(&c));
    }
    println!("{}", Rc::strong_count(&b));
}
