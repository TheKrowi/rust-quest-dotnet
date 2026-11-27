// basics3 · The Thermostat (reference solution)

pub fn convert(reading: &str) -> String {
    let Some((unit, value)) = reading.split_once(':') else {
        return String::from("invalid");
    };
    let value: f64 = match value.trim().parse() {
        Ok(v) => v,
        Err(_) => return String::from("invalid"),
    };
    match unit {
        "C" => format!("{value:.1}°C = {:.1}°F", value * 9.0 / 5.0 + 32.0),
        "F" => format!("{value:.1}°F = {:.1}°C", (value - 32.0) * 5.0 / 9.0),
        _ => String::from("invalid"),
    }
}

fn main() {
    for reading in ["C:21", "F:98.6", "K:0"] {
        println!("{reading} -> {}", convert(reading));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celsius_to_fahrenheit() {
        assert_eq!(convert("C:100"), "100.0°C = 212.0°F");
        assert_eq!(convert("C:37.5"), "37.5°C = 99.5°F");
    }

    #[test]
    fn fahrenheit_to_celsius() {
        assert_eq!(convert("F:32"), "32.0°F = 0.0°C");
        assert_eq!(convert("F:-40"), "-40.0°F = -40.0°C");
    }

    #[test]
    fn rejects_garbage() {
        assert_eq!(convert("K:10"), "invalid");
        assert_eq!(convert("C:hot"), "invalid");
        assert_eq!(convert("100"), "invalid");
    }
}
