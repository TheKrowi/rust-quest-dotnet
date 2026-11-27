// basics3 · 👹 BOSS: The Thermostat
//
// 🟦 C#    var parts = reading.Split(':');
//          if (parts.Length != 2 || !double.TryParse(parts[1], out var v)) return "invalid";
//          return parts[0] switch { "C" => $"{v:F1}°C = {v * 9 / 5 + 32:F1}°F", ... };
// 🦀 Rust  split_once, parse::<f64>(), match on a &str, format!("{v:.1}")
//
// Convert a reading to the other unit, always with one decimal:
//   "C:100"  -> "100.0°C = 212.0°F"
//   "F:32"   -> "32.0°F = 0.0°C"
//   "C:37.5" -> "37.5°C = 99.5°F"
// Anything malformed -> "invalid"   (unknown unit, no ':', not a number)
//
// Useful tools:
//   reading.split_once(':')      -> Option<(&str, &str)>, None if there's no ':'
//   text.trim().parse::<f64>()   -> Result<f64, _>, like double.TryParse
//   match unit { "C" => ..., "F" => ..., _ => ... }
//   format!("{value:.1}°C")      -> like $"{value:F1}°C"
//
// Option and Result get their own chapter later. For now, `match` on them, or
// use `let Some(x) = ... else { return ...; };` to bail out early.
//
// ✅ Replace the todo!() and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub fn convert(reading: &str) -> String {
    todo!("convert the reading")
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
