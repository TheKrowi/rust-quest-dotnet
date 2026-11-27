// ownership3 · The Order Desk (reference solution)

#[derive(Debug)]
pub struct Order {
    pub customer: String,
    pub items: Vec<String>,
}

pub fn summarize(order: &Order) -> String {
    format!("{} ordered {} item(s)", order.customer, order.items.len())
}

/// The customer with the most items. On a tie, the first one wins.
pub fn most_items(orders: &[Order]) -> String {
    let mut best = &orders[0];
    for order in orders {
        if order.items.len() > best.items.len() {
            best = order;
        }
    }
    best.customer.clone()
}

/// A summary of every order, plus the customer with the most items.
pub fn process(orders: Vec<Order>) -> (Vec<String>, String) {
    let summaries: Vec<String> = orders.iter().map(summarize).collect();
    let winner = most_items(&orders);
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
