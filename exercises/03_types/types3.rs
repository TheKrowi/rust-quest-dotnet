// types3 · 👹 BOSS: The Order State Machine
//
// 🟦 C#    The State pattern: an IOrderState interface, four classes, and a
//          context object that swaps them. Or a status enum plus a pile of nullable
//          fields (TrackingNumber is only valid when Status == Shipped... promise!).
// 🦀 Rust  One enum per concept. Each state carries exactly the data that's valid
//          in that state. A shipped order without a tracking number can't exist.
//
// Implement `apply`. Rules:
//   Draft         + AddItem   -> Draft with one more item
//   Draft         + Pay       -> Paid   (only when the draft has at least 1 item)
//   Paid          + Ship      -> Shipped
//   Draft or Paid + Cancel    -> Cancelled
//   anything else             -> the order, unchanged
//
// Tip: match on a tuple, `match (order, event) { ... }`, and use match guards
// (`... if items > 0 =>`) and or-patterns (`A { .. } | B { .. }`).
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

#[derive(Debug, Clone, PartialEq)]
pub enum Order {
    Draft { items: u32 },
    Paid { items: u32, amount_cents: u64 },
    Shipped { tracking: String },
    Cancelled { reason: String },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    AddItem,
    Pay { amount_cents: u64 },
    Ship { tracking: String },
    Cancel { reason: String },
}

pub fn apply(order: Order, event: Event) -> Order {
    todo!()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(events: Vec<Event>) -> Order {
        events.into_iter().fold(Order::Draft { items: 0 }, apply)
    }

    #[test]
    fn happy_path() {
        let order = run(vec![
            Event::AddItem,
            Event::AddItem,
            Event::Pay { amount_cents: 1999 },
            Event::Ship { tracking: "TRACK-1".into() },
        ]);
        assert_eq!(order, Order::Shipped { tracking: "TRACK-1".into() });
    }

    #[test]
    fn counts_items_and_amount() {
        let order = run(vec![Event::AddItem, Event::AddItem, Event::AddItem, Event::Pay { amount_cents: 500 }]);
        assert_eq!(order, Order::Paid { items: 3, amount_cents: 500 });
    }

    #[test]
    fn cannot_pay_for_an_empty_draft() {
        assert_eq!(run(vec![Event::Pay { amount_cents: 100 }]), Order::Draft { items: 0 });
    }

    #[test]
    fn cannot_ship_unpaid_orders() {
        let order = run(vec![Event::AddItem, Event::Ship { tracking: "X".into() }]);
        assert_eq!(order, Order::Draft { items: 1 });
    }

    #[test]
    fn cancelling() {
        let cancelled = run(vec![Event::AddItem, Event::Cancel { reason: "changed my mind".into() }]);
        assert_eq!(cancelled, Order::Cancelled { reason: "changed my mind".into() });

        let shipped = Order::Shipped { tracking: "T".into() };
        let still_shipped = apply(shipped.clone(), Event::Cancel { reason: "too late".into() });
        assert_eq!(still_shipped, shipped);
    }
}
