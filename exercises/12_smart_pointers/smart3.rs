// smart3 · 👹 BOSS: The Shared Shopping Cart
//
// 🟦 C#    var cart = new Cart();
//          var checkout = new Checkout(cart);        // both hold a reference...
//          var recommender = new Recommender(cart);  // ...and both may change the cart
// 🦀 Rust  Rc gives shared ownership, but only read access. To change a shared
//          value, wrap it in RefCell: Rc<RefCell<Cart>>.
//            cart.borrow()        -> read access   (like &Cart)
//            cart.borrow_mut()    -> write access  (like &mut Cart)
//
// RefCell enforces the borrowing rule (many readers OR one writer) at RUNTIME
// instead of compile time: calling borrow_mut() while a borrow() is still alive
// panics. So keep each borrow short: borrow, do the thing, let it go.
//
// Build:
//   new_cart()                       an empty shared cart
//   add_item(&cart, name, cents)     adds an item
//   Checkout::new(&cart).total()     the sum of all item prices, in cents
//   Recommender::new(&cart).suggest()
//       if the cart contains a "Rust book" and no "Ferris plush" yet,
//       add a "Ferris plush" for 1500 cents (calling it twice adds it once)
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Default)]
pub struct Cart {
    pub items: Vec<(String, u32)>,
}

pub type SharedCart = Rc<RefCell<Cart>>;

pub struct Checkout {
    cart: SharedCart,
}

pub struct Recommender {
    cart: SharedCart,
}

pub fn new_cart() -> SharedCart {
    todo!()
}

pub fn add_item(cart: &SharedCart, name: &str, cents: u32) {
    todo!()
}

impl Checkout {
    pub fn new(cart: &SharedCart) -> Checkout {
        todo!()
    }

    pub fn total(&self) -> u32 {
        todo!()
    }
}

impl Recommender {
    pub fn new(cart: &SharedCart) -> Recommender {
        todo!()
    }

    pub fn suggest(&self) {
        todo!()
    }
}

fn main() {
    let cart = new_cart();
    add_item(&cart, "Rust book", 4500);
    Recommender::new(&cart).suggest();
    println!("total: {} cents", Checkout::new(&cart).total());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_sees_the_same_cart() {
        let cart = new_cart();
        let checkout = Checkout::new(&cart);
        let recommender = Recommender::new(&cart);
        add_item(&cart, "Rust book", 4500);
        recommender.suggest();
        recommender.suggest();
        assert_eq!(checkout.total(), 6000);
        assert_eq!(cart.borrow().items.len(), 2);
        assert_eq!(Rc::strong_count(&cart), 3);
    }

    #[test]
    fn only_suggests_for_book_buyers() {
        let cart = new_cart();
        add_item(&cart, "Coffee", 300);
        Recommender::new(&cart).suggest();
        assert_eq!(Checkout::new(&cart).total(), 300);
    }

    #[test]
    fn an_empty_cart_costs_nothing() {
        assert_eq!(Checkout::new(&new_cart()).total(), 0);
    }
}
