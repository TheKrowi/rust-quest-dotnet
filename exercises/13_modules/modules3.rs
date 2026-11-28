// modules3 · 👹 BOSS: The Tidy Storefront
//
// 🟦 C#    A library exposes a clean public API and hides its internals:
//          public types in the root namespace, `internal` helpers, maybe a
//          `global using` file so callers get everything with one line.
// 🦀 Rust  Same idea with re-exports: `pub use` makes an item available under
//          another path, so callers never need to know your internal layout.
//            pub use model::Item;       // now `store::Item` works
//          A "prelude" module that re-exports the common items is a Rust
//          convention: `use store::prelude::*;` brings them all in.
//
// The `store` module is split into private sub-modules (model, pricing).
// Users of `store` must be able to write:
//   store::Item { .. }          store::Store::new()        store::total(&items)
//   use store::prelude::*;      (giving them Item, Store and total)
// But NOT reach the internals: keep `model` and `pricing` private, and keep
// `pricing::with_discount` an implementation detail.
//
// ✅ Make it compile and make the tests pass. Only add re-exports and a prelude:
//    don't move code around.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

mod store {
    mod model {
        #[derive(Debug, Clone, PartialEq)]
        pub struct Item {
            pub name: String,
            pub price_cents: u32,
        }
    }

    mod pricing {
        use super::model::Item;

        pub fn total(items: &[Item]) -> u32 {
            items.iter().map(|item| item.price_cents).sum()
        }

        pub fn with_discount(total: u32, percent: u32) -> u32 {
            total - total * percent / 100
        }
    }

    #[derive(Default)]
    pub struct Store {
        items: Vec<model::Item>,
    }

    impl Store {
        pub fn new() -> Store {
            Store::default()
        }

        pub fn add(&mut self, item: model::Item) {
            self.items.push(item);
        }

        pub fn checkout(&self, discount_percent: u32) -> u32 {
            pricing::with_discount(pricing::total(&self.items), discount_percent)
        }
    }

    // TODO: re-export what users need, and add a `prelude` module.
}

fn main() {
    let mut shop = store::Store::new();
    shop.add(store::Item { name: "Rust book".into(), price_cents: 4500 });
    println!("{} cents", shop.checkout(10));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, price_cents: u32) -> store::Item {
        store::Item {
            name: name.to_string(),
            price_cents,
        }
    }

    #[test]
    fn checks_out_with_a_discount() {
        let mut shop = store::Store::new();
        shop.add(item("Rust book", 4500));
        shop.add(item("Ferris plush", 1500));
        assert_eq!(shop.checkout(10), 5400);
    }

    #[test]
    fn totals_a_list() {
        assert_eq!(store::total(&[item("a", 100), item("b", 250)]), 350);
    }

    #[test]
    fn the_prelude_has_everything() {
        use store::prelude::*;
        let mut shop = Store::new();
        shop.add(Item {
            name: "Coffee".into(),
            price_cents: 300,
        });
        assert_eq!(total(&[item("x", 1)]), 1);
        assert_eq!(shop.checkout(0), 300);
    }
}
