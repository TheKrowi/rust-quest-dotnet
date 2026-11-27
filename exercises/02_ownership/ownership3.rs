// ownership3 · 👹 BOSS: The Order Desk
//
// Someone ported this from C# line by line. In C# every `Order` is a reference,
// so `var best = orders[0];` just copies a pointer. In Rust, values have one
// owner, and this code keeps trying to move things it doesn't own.
//
// 🟦 C#    Order best = orders[0];       // copies a reference
// 🦀 Rust  let best = &orders[0];        // borrows; plain `orders[0]` would move
//
// Fix every compile error. Rules of the fight:
//   - don't clone whole orders (no #[derive(Clone)] on Order)
//   - `.clone()` on a String is fine where you truly need an owned copy
//   - `process` must keep its signature: the tests call it
// Tip: change `summarize` and `most_items` so they borrow instead of taking ownership.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

#[derive(Debug)]
pub struct Order {
    pub customer: String,
    pub items: Vec<String>,
}

pub fn summarize(order: Order) -> String {
    format!("{} ordered {} item(s)", order.customer, order.items.len())
}

/// The customer with the most items. On a tie, the first one wins.
pub fn most_items(orders: Vec<Order>) -> String {
    let mut best = orders[0];
    for order in orders {
        if order.items.len() > best.items.len() {
            best = order;
        }
    }
    best.customer
}

/// A summary of every order, plus the customer with the most items.
pub fn process(orders: Vec<Order>) -> (Vec<String>, String) {
    let summaries: Vec<String> = orders.iter().map(|order| summarize(order)).collect();
    let winner = most_items(orders);
    (summaries, winner)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn order(customer: &str, items: &[&str]) -> Order {
        Order {
            customer: customer.to_string(),
            items: items.iter().map(|i| i.to_string()).collect(),
        }
    }

    fn sample() -> Vec<Order> {
        vec![
            order("Ada", &["keyboard", "mouse"]),
            order("Linus", &["laptop", "dock", "cable"]),
            order("Grace", &["monitor"]),
        ]
    }

    #[test]
    fn summarizes_every_order() {
        let (summaries, _) = process(sample());
        assert_eq!(
            summaries,
            vec![
                "Ada ordered 2 item(s)",
                "Linus ordered 3 item(s)",
                "Grace ordered 1 item(s)"
            ]
        );
    }

    #[test]
    fn finds_the_biggest_order() {
        let (_, winner) = process(sample());
        assert_eq!(winner, "Linus");
    }

    #[test]
    fn tie_goes_to_the_first() {
        let orders = vec![order("A", &["x"]), order("B", &["y"])];
        assert_eq!(process(orders).1, "A");
    }
}
