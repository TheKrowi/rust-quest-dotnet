// testing2 · Tests that return Result (reference solution)

/// "21.5C" -> 21.5,  "70F" -> 21.1 (converted to Celsius). Anything else is an error.
pub fn parse_temperature(text: &str) -> Result<f64, String> {
    let text = text.trim();
    if let Some(celsius) = text.strip_suffix('C') {
        celsius.parse::<f64>().map_err(|e| format!("bad number in {text:?}: {e}"))
    } else if let Some(fahrenheit) = text.strip_suffix('F') {
        let f = fahrenheit.parse::<f64>().map_err(|e| format!("bad number in {text:?}: {e}"))?;
        Ok((f - 32.0) * 5.0 / 9.0)
    } else {
        Err(format!("{text:?} has no unit (C or F)"))
    }
}

fn main() {
    println!("{:?}", parse_temperature("70F"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_celsius() -> Result<(), String> {
        let t = parse_temperature("21.5C")?;
        assert_eq!(t, 21.5);
        Ok(())
    }

    #[test]
    fn converts_fahrenheit() -> Result<(), String> {
        let t = parse_temperature(" 70F ")?;
        assert!((t - 21.1).abs() < 0.1, "70F should be about 21.1C, got {t}");
        Ok(())
    }

    #[test]
    fn rejects_text_without_a_unit() {
        assert!(matches!(parse_temperature("hot"), Err(_)));
        assert!(matches!(parse_temperature("12.5K"), Err(_)));
    }
}
