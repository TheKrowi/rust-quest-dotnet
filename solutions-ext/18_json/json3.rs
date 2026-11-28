// json3 · The Event Feed (reference solution)

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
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
    serde_json::from_str(json).map_err(|e| e.to_string())
}

pub fn summarize(events: &[Event]) -> Summary {
    let mut summary = Summary::default();
    for event in events {
        match event {
            Event::Xp { amount, .. } => summary.total_xp += amount,
            Event::Badge { name } => summary.badges.push(name.clone()),
            Event::LevelUp { level, .. } => {
                summary.highest_level = summary.highest_level.max(Some(*level));
            }
        }
    }
    summary
}

pub fn summarize_json(json: &str) -> Result<Summary, String> {
    let events = parse_events(json).map_err(|e| format!("invalid event feed: {e}"))?;
    Ok(summarize(&events))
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
