// smart3 · The Shared Shopping Cart (reference solution)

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
    Rc::new(RefCell::new(Cart::default()))
}

pub fn add_item(cart: &SharedCart, name: &str, cents: u32) {
    cart.borrow_mut().items.push((name.to_string(), cents));
}

impl Checkout {
    pub fn new(cart: &SharedCart) -> Checkout {
        Checkout {
            cart: Rc::clone(cart),
        }
    }

    pub fn total(&self) -> u32 {
        self.cart.borrow().items.iter().map(|(_, cents)| cents).sum()
    }
}

impl Recommender {
    pub fn new(cart: &SharedCart) -> Recommender {
        Recommender {
            cart: Rc::clone(cart),
        }
    }

    pub fn suggest(&self) {
        // Read first, and let that borrow end before borrowing mutably.
        let (has_book, has_plush) = {
            let cart = self.cart.borrow();
            let has = |wanted: &str| cart.items.iter().any(|(name, _)| name == wanted);
            (has("Rust book"), has("Ferris plush"))
        };
        if has_book && !has_plush {
            add_item(&self.cart, "Ferris plush", 1500);
        }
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
