// json2 · Shaping the JSON
//
// 🟦 C#    [JsonPropertyName("xp")]                                      public int TotalXp { get; set; }
//          new JsonSerializerOptions { PropertyNamingPolicy = JsonNamingPolicy.CamelCase }
//          [JsonIgnore(Condition = JsonIgnoreCondition.WhenWritingNull)]  public string? Favourite { get; set; }
// 🦀 Rust  Attributes on the type and its fields:
//          #[serde(rename_all = "camelCase")]                    on the struct: player_name -> playerName
//          #[serde(rename = "xp")]                               on a field: use this exact name
//          #[serde(default)]                                     on a field: missing -> Default (0, "", None, ...)
//          #[serde(skip_serializing_if = "Option::is_none")]     on a field: leave out None
//
// A JavaScript front end expects this shape for a quest card:
//   {"playerName":"Ada","xp":120,"bestStreak":3}
//   {"playerName":"Ada","xp":120,"bestStreak":3,"favouriteChapter":"Iterators"}
// Older clients sometimes leave out bestStreak: treat that as 0.
//
// ✅ Add the right serde attributes (don't rename the Rust fields) so the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuestCard {
    pub player_name: String,
    pub total_xp: u32,
    pub best_streak: u32,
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
