mod shop {
    pub struct Price {
        pub cents: u32,
        currency: String,
    }

    impl Price {
        pub fn euros(cents: u32) -> Price {
            Price { cents, currency: String::from("EUR") }
        }
    }
}

fn main() {
    let price = shop::Price::euros(250);
    println!("{} {}", price.cents, price.currency);
}
