// json1 · Serialize and Deserialize (reference solution)

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub name: String,
    pub level: u32,
    pub badges: Vec<String>,
}

pub fn to_json(player: &Player) -> String {
    serde_json::to_string(player).expect("a Player always serializes")
}

pub fn from_json(json: &str) -> Result<Player, String> {
    serde_json::from_str(json).map_err(|e| e.to_string())
}

fn main() {
    let ada = Player { name: "Ada".into(), level: 3, badges: vec!["Hatchling".into()] };
    println!("{}", to_json(&ada));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ada() -> Player {
        Player { name: "Ada".into(), level: 3, badges: vec!["Hatchling".into()] }
    }

    #[test]
    fn serializes() {
        assert_eq!(to_json(&ada()), r#"{"name":"Ada","level":3,"badges":["Hatchling"]}"#);
    }

    #[test]
    fn round_trips() {
        assert_eq!(from_json(&to_json(&ada())), Ok(ada()));
    }

    #[test]
    fn ignores_unknown_fields() {
        let json = r#"{"name":"Ada","level":3,"badges":[],"favourite_colour":"orange"}"#;
        assert_eq!(from_json(json).map(|p| p.level), Ok(3));
    }

    #[test]
    fn reports_bad_input() {
        let missing = from_json(r#"{"name":"Ada"}"#).unwrap_err();
        assert!(missing.contains("missing field `level`"), "got: {missing}");
        assert!(from_json("not json").is_err());
    }
}
