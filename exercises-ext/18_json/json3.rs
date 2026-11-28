// json3 · 👹 BOSS: The Event Feed
//
// This game's browser page receives events as JSON, like:
//   [{"kind":"xp","exercise":"basics1","amount":10},
//    {"kind":"badge","name":"Hatchling"},
//    {"kind":"level_up","level":2,"title":"Hello-World Tourist"}]
// (The game itself is written in Rust: look at the Reward enum in quest/src/progress.rs.)
//
// 🟦 C#    [JsonPolymorphic(TypeDiscriminatorPropertyName = "kind")]
//          [JsonDerivedType(typeof(XpEvent), "xp")] ... one class per event type
// 🦀 Rust  One enum, with the tag field named by an attribute:
//          #[serde(tag = "kind", rename_all = "snake_case")]
//          enum Event { Xp { ... }, Badge { ... }, LevelUp { ... } }
//          LevelUp becomes "level_up" thanks to rename_all.
//
// Without the attribute, serde uses its default "externally tagged" format:
// {"Xp":{"exercise":"basics1","amount":10}}. That's not what the feed sends.
//
// Build:
//   parse_events(json)     the events, or Err with serde's message
//   summarize(&events)     total XP, badge names in order, the highest level (if any)
//   summarize_json(json)   both together; on failure: Err("invalid event feed: <serde's message>")
//
// ✅ Fix the enum and replace the todo!()s so the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Event {
    Xp { exercise: String, amount: u32 },
    Badge { name: String },
    LevelUp { level: u32, title: String },
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Summary {
    pub total_xp: u32,
    pub badges: Vec<String>,
    pub highest_level: Option<u32>,
}

pub fn parse_events(json: &str) -> Result<Vec<Event>, String> {
    todo!()
}

pub fn summarize(events: &[Event]) -> Summary {
    todo!()
}

pub fn summarize_json(json: &str) -> Result<Summary, String> {
    todo!()
}

fn main() {
    let feed = r#"[{"kind":"xp","exercise":"basics1","amount":10},{"kind":"badge","name":"Hatchling"}]"#;
    println!("{:?}", summarize_json(feed));
}

#[cfg(test)]
mod tests {
    use super::*;

    const FEED: &str = r#"[
        {"kind":"xp","exercise":"basics1","amount":10},
        {"kind":"badge","name":"Hatchling"},
        {"kind":"xp","exercise":"basics2","amount":20},
        {"kind":"level_up","level":2,"title":"Hello-World Tourist"},
        {"kind":"badge","name":"Clean Hands"}
    ]"#;

    #[test]
    fn parses_tagged_events() {
        let events = parse_events(FEED).unwrap();
        assert_eq!(events.len(), 5);
        assert_eq!(events[0], Event::Xp { exercise: "basics1".into(), amount: 10 });
        assert_eq!(events[3], Event::LevelUp { level: 2, title: "Hello-World Tourist".into() });
    }

    #[test]
    fn summarizes() {
        let summary = summarize(&parse_events(FEED).unwrap());
        assert_eq!(
            summary,
            Summary {
                total_xp: 30,
                badges: vec!["Hatchling".into(), "Clean Hands".into()],
                highest_level: Some(2),
            }
        );
        assert_eq!(summarize(&[]), Summary::default());
    }

    #[test]
    fn rejects_unknown_kinds() {
        let error = parse_events(r#"[{"kind":"dance"}]"#).unwrap_err();
        assert!(error.contains("unknown variant `dance`"), "got: {error}");
    }

    #[test]
    fn explains_broken_feeds() {
        let error = summarize_json(r#"{"kind":"xp"}"#).unwrap_err();
        assert!(error.starts_with("invalid event feed: "), "got: {error}");
        assert_eq!(summarize_json("[]"), Ok(Summary::default()));
    }
}
