use std::cell::RefCell;

fn main() {
    let cart = RefCell::new(vec![1]);
    let reading = cart.borrow();
    cart.borrow_mut().push(2);
    println!("{}", reading.len());
}
