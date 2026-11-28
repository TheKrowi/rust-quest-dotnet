// json1 · Serialize and Deserialize
//
// 🟦 C#    var json = JsonSerializer.Serialize(player);           // reflection at runtime
//          var back = JsonSerializer.Deserialize<Player>(json);
// 🦀 Rust  let json = serde_json::to_string(&player)?;             // code generated at compile time
//          let back: Player = serde_json::from_str(&json)?;
//
// serde ("SERialize/DEserialize") is the standard for converting Rust values
// to and from JSON, TOML, YAML and more. You opt in per type with a derive:
//     #[derive(Serialize, Deserialize)]
// and serde generates the conversion code at compile time: no reflection, and a
// type that can't be serialized is a compile error instead of a runtime surprise.
//
// Deserializing is strict by default: a missing field is an error (unless you
// say otherwise; that's the next exercise), and unknown extra fields are ignored.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq)]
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
