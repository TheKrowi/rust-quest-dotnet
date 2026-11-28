// closures3 · 👹 BOSS: The Event Bus
//
// 🟦 C#    public event Action<string> OrderPaid;
//          OrderPaid += payload => SendEmail(payload);
//          OrderPaid?.Invoke("#42");
// 🦀 Rust  No events built in, but closures stored in a collection do the same job.
//          A collection holds ONE type, and every closure has its own type, so you
//          store them boxed as trait objects: Box<dyn Fn(&str) -> String>.
//
// Build a tiny event bus:
//   subscribe(topic, handler)   remembers the handler for that topic
//   publish(topic, payload)     calls every handler of that topic, in subscription
//                               order, and returns what each one returned
// Publishing a topic nobody subscribed to returns an empty Vec.
//
// Handlers can capture state (like a prefix), so they are stored for as long as
// the bus lives. That's what the `+ 'static` in the bound says: the closure
// doesn't borrow anything short-lived (use `move` closures).
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::HashMap;

pub type Handler = Box<dyn Fn(&str) -> String>;

#[derive(Default)]
pub struct EventBus {
    subscribers: HashMap<String, Vec<Handler>>,
}

impl EventBus {
    pub fn new() -> EventBus {
        EventBus::default()
    }

    pub fn subscribe<F>(&mut self, topic: &str, handler: F)
    where
        F: Fn(&str) -> String + 'static,
    {
        todo!()
    }

    pub fn publish(&self, topic: &str, payload: &str) -> Vec<String> {
        todo!()
    }
}

fn main() {
    let mut bus = EventBus::new();
    bus.subscribe("order.paid", |id| format!("email sent for {id}"));
    println!("{:?}", bus.publish("order.paid", "#42"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calls_handlers_in_order() {
        let mut bus = EventBus::new();
        bus.subscribe("order.paid", |id| format!("email: {id}"));
        bus.subscribe("order.paid", |id| format!("invoice: {id}"));
        assert_eq!(bus.publish("order.paid", "#42"), vec!["email: #42", "invoice: #42"]);
    }

    #[test]
    fn keeps_topics_apart() {
        let mut bus = EventBus::new();
        bus.subscribe("order.paid", |id| format!("paid {id}"));
        bus.subscribe("order.shipped", |id| format!("shipped {id}"));
        assert_eq!(bus.publish("order.shipped", "#7"), vec!["shipped #7"]);
        assert!(bus.publish("order.cancelled", "#7").is_empty());
    }

    #[test]
    fn handlers_can_capture_state() {
        let mut bus = EventBus::new();
        let prefix = String::from("audit");
        bus.subscribe("login", move |user| format!("{prefix}: {user} logged in"));
        assert_eq!(bus.publish("login", "ada"), vec!["audit: ada logged in"]);
        assert_eq!(bus.publish("login", "linus"), vec!["audit: linus logged in"]);
    }
}
