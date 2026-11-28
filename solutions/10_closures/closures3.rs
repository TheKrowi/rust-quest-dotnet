// closures3 · The Event Bus (reference solution)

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
        self.subscribers
            .entry(topic.to_string())
            .or_default()
            .push(Box::new(handler));
    }

    pub fn publish(&self, topic: &str, payload: &str) -> Vec<String> {
        match self.subscribers.get(topic) {
            Some(handlers) => handlers.iter().map(|handler| handler(payload)).collect(),
            None => Vec::new(),
        }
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
