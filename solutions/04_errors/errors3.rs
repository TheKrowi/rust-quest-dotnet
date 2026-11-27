// errors3 · The Config Loader (reference solution)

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
        match self {
            ConfigError::MissingKey(key) => write!(f, "missing key: {key}"),
            ConfigError::InvalidNumber { key } => write!(f, "invalid number for {key}"),
            ConfigError::OutOfRange { key, value } => write!(f, "{key} out of range: {value}"),
        }
    }
}

impl std::error::Error for ConfigError {}

/// The raw value for `key`. The result borrows from `text`, hence the lifetime.
fn lookup<'a>(text: &'a str, key: &str) -> Result<&'a str, ConfigError> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .find(|(k, _)| k.trim() == key)
        .map(|(_, v)| v.trim())
        .ok_or_else(|| ConfigError::MissingKey(key.to_string()))
}

fn number(raw: &str, key: &str) -> Result<i64, ConfigError> {
    raw.parse::<i64>().map_err(|_| ConfigError::InvalidNumber {
        key: key.to_string(),
    })
}

pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let port_raw = lookup(text, "port")?;
    let workers_raw = lookup(text, "workers")?;
    let port = number(port_raw, "port")?;
    let workers = number(workers_raw, "workers")?;
    let port = u16::try_from(port).map_err(|_| ConfigError::OutOfRange {
        key: "port".to_string(),
        value: port,
    })?;
    let workers = u8::try_from(workers).map_err(|_| ConfigError::OutOfRange {
        key: "workers".to_string(),
        value: workers,
    })?;
    Ok(Config { port, workers })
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
