// types1 · Records, Rust style
//
// 🟦 C#    public record Money(long Cents, string Currency);
//          // the compiler generates Equals, GetHashCode, ToString, `with` copies
// 🦀 Rust  #[derive(Debug, Clone, PartialEq)]
//          pub struct Money { cents: i64, currency: String }
//
// Rust structs get nothing for free: no equality, no printing, no copying.
// You opt in per capability with #[derive(...)]:
//   Debug     -> {:?} formatting (what assert_eq! prints when it fails)
//   Clone     -> an explicit .clone() deep copy
//   PartialEq -> ==
// Methods live in a separate `impl` block. A function without `self` is an
// "associated function", Rust's take on a static factory or constructor.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

// TODO 1: let the tests compare and print Money.
pub struct Money {
    cents: i64,
    currency: String,
}

impl Money {
    /// Associated function: called as `Money::new(...)`.
    pub fn new(cents: i64, currency: &str) -> Money {
        Money {
            cents,
            currency: currency.to_string(),
        }
    }

    /// TODO 2: "12.50 EUR". Always two decimals.
    pub fn display(&self) -> String {
        todo!()
    }

    /// TODO 3: a NEW Money worth `factor` times as much. `self` stays unchanged.
    pub fn times(&self, factor: i64) -> Money {
        todo!()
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
