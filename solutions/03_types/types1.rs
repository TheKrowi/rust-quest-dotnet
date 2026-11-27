// types1 · Records, Rust style (reference solution)

#[derive(Debug, Clone, PartialEq)]
pub struct Money {
    cents: i64,
    currency: String,
}

impl Money {
    pub fn new(cents: i64, currency: &str) -> Money {
        Money {
            cents,
            currency: currency.to_string(),
        }
    }

    pub fn display(&self) -> String {
        format!("{}.{:02} {}", self.cents / 100, self.cents % 100, self.currency)
    }

    pub fn times(&self, factor: i64) -> Money {
        Money {
            cents: self.cents * factor,
            currency: self.currency.clone(),
        }
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays() {
        assert_eq!(Money::new(1250, "EUR").display(), "12.50 EUR");
        assert_eq!(Money::new(5, "USD").display(), "0.05 USD");
    }

    #[test]
    fn multiplies_without_mutating() {
        let price = Money::new(300, "EUR");
        let total = price.times(3);
        assert_eq!(total, Money::new(900, "EUR"));
        assert_eq!(price, Money::new(300, "EUR"));
    }

    #[test]
    fn clones_are_equal() {
        let price = Money::new(199, "SEK");
        let copy = price.clone();
        assert_eq!(copy, price);
    }
}
