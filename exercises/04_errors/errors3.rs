// errors3 · 👹 BOSS: The Config Loader
//
// 🟦 C#    class ConfigException : Exception { ... }
//          class MissingKeyException : ConfigException { ... }
//          catch (MissingKeyException e) when (...) { ... }
// 🦀 Rust  One enum lists every way the operation can fail. Callers `match` on
//          it, and the compiler tells them when you add a new failure mode.
//
// Parse text like
//     port = 8080
//     workers = 4
// into a Config. Keys can be in any order; spaces around keys and values are fine.
//
// Errors, checked in this order:
//   1. port missing                 -> MissingKey("port")
//   2. workers missing              -> MissingKey("workers")
//   3. port isn't an integer        -> InvalidNumber { key: "port" }
//   4. workers isn't an integer     -> InvalidNumber { key: "workers" }
//   5. port doesn't fit in a u16    -> OutOfRange { key: "port", value }
//   6. workers doesn't fit in a u8  -> OutOfRange { key: "workers", value }
// (Parse the numbers as i64 first, then narrow them with u16::try_from / u8::try_from.)
//
// Also implement Display, Rust's ToString/Message:
//   MissingKey      -> "missing key: port"
//   InvalidNumber   -> "invalid number for workers"
//   OutOfRange      -> "workers out of range: 300"
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::fmt;

#[derive(Debug, PartialEq)]
pub struct Config {
    pub port: u16,
    pub workers: u8,
}

#[derive(Debug, PartialEq)]
pub enum ConfigError {
    MissingKey(String),
    InvalidNumber { key: String },
    OutOfRange { key: String, value: i64 },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

// Marks ConfigError as a "real" error type, so `?` can convert it into
// Box<dyn std::error::Error>. That's Rust's catch-all, like catching `Exception`.
impl std::error::Error for ConfigError {}

pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    todo!()
}

fn main() {
    match parse_config("port = 8080\nworkers = 300") {
        Ok(config) => println!("{config:?}"),
        Err(error) => println!("could not load config: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_valid_config() {
        assert_eq!(
            parse_config("port=8080\nworkers=4"),
            Ok(Config { port: 8080, workers: 4 })
        );
    }

    #[test]
    fn tolerates_spaces_and_any_order() {
        assert_eq!(
            parse_config("  workers = 2\n port = 80 \n"),
            Ok(Config { port: 80, workers: 2 })
        );
    }

    #[test]
    fn reports_missing_keys() {
        assert_eq!(parse_config("workers=4"), Err(ConfigError::MissingKey("port".into())));
        assert_eq!(parse_config("port=80"), Err(ConfigError::MissingKey("workers".into())));
    }

    #[test]
    fn reports_bad_numbers() {
        assert_eq!(
            parse_config("port=eighty\nworkers=4"),
            Err(ConfigError::InvalidNumber { key: "port".into() })
        );
    }

    #[test]
    fn reports_out_of_range() {
        assert_eq!(
            parse_config("port=80\nworkers=300"),
            Err(ConfigError::OutOfRange { key: "workers".into(), value: 300 })
        );
        assert_eq!(
            parse_config("port=-1\nworkers=1"),
            Err(ConfigError::OutOfRange { key: "port".into(), value: -1 })
        );
    }

    #[test]
    fn has_readable_messages() {
        assert_eq!(ConfigError::MissingKey("port".into()).to_string(), "missing key: port");
        assert_eq!(
            ConfigError::InvalidNumber { key: "workers".into() }.to_string(),
            "invalid number for workers"
        );
        assert_eq!(
            ConfigError::OutOfRange { key: "workers".into(), value: 300 }.to_string(),
            "workers out of range: 300"
        );
    }

    #[test]
    fn question_mark_converts_to_box_dyn_error() {
        fn load() -> Result<u16, Box<dyn std::error::Error>> {
            let config = parse_config("workers=1")?;
            Ok(config.port)
        }
        assert_eq!(load().unwrap_err().to_string(), "missing key: port");
    }
}
