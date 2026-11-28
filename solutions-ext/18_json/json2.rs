// json2 · Shaping the JSON (reference solution)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestCard {
    pub player_name: String,
    #[serde(rename = "xp")]
    pub total_xp: u32,
    #[serde(default)]
    pub best_streak: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favourite_chapter: Option<String>,
}

pub fn to_json(card: &QuestCard) -> String {
    serde_json::to_string(card).expect("a QuestCard always serializes")
}

pub fn from_json(json: &str) -> Result<QuestCard, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

fn main() {
    let card = QuestCard {
        player_name: "Ada".into(),
        total_xp: 120,
        best_streak: 3,
        favourite_chapter: None,
    };
    println!("{}", to_json(&card));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(favourite: Option<&str>) -> QuestCard {
        QuestCard {
            player_name: "Ada".into(),
            total_xp: 120,
            best_streak: 3,
            favourite_chapter: favourite.map(String::from),
        }
    }

    #[test]
    fn uses_the_front_end_names() {
        assert_eq!(to_json(&card(None)), r#"{"playerName":"Ada","xp":120,"bestStreak":3}"#);
    }

    #[test]
    fn includes_the_favourite_when_there_is_one() {
        assert_eq!(
            to_json(&card(Some("Iterators"))),
            r#"{"playerName":"Ada","xp":120,"bestStreak":3,"favouriteChapter":"Iterators"}"#
        );
    }

    #[test]
    fn reads_what_it_writes() {
        assert_eq!(from_json(&to_json(&card(Some("Lifetimes")))), Ok(card(Some("Lifetimes"))));
    }

    #[test]
    fn accepts_old_clients_without_a_streak() {
        let old = from_json(r#"{"playerName":"Linus","xp":40}"#).expect("old cards should load");
        assert_eq!(old.best_streak, 0);
        assert_eq!(old.favourite_chapter, None);
    }
}
