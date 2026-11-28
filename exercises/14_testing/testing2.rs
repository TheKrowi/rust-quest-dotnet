// testing2 · Tests that return Result
//
// 🟦 C#    var t = ParseTemperature("21.5C");   // an exception fails the test
// 🦀 Rust  let t = parse_temperature("21.5C")?;  // `?` needs a function that returns Result
//
// A test can return Result<(), E>: Ok(()) means it passed, an Err fails it and
// prints the error. Then you can use `?` inside the test instead of .unwrap()
// everywhere, and a failure tells you which step went wrong.
//
// Two more tools worth knowing:
//   assert!(matches!(value, Pattern))   checks the shape of a value, e.g. Err(_)
//   /// ```  examples in doc comments ```  are run as tests too ("doctests")
// And besides these unit tests, files in a tests/ folder are integration tests:
// they can only use your crate's public API, like a separate test project in C#.
//
// ✅ This time the code is fine: fix the TESTS so they compile and pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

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
    fn parses_celsius() {
        let t = parse_temperature("21.5C")?;
        assert_eq!(t, 21.5);
    }

    #[test]
    fn converts_fahrenheit() {
        let t = parse_temperature(" 70F ")?;
        assert!((t - 21.1).abs() < 0.1, "70F should be about 21.1C, got {t}");
    }

    #[test]
    fn rejects_text_without_a_unit() {
        assert!(matches!(parse_temperature("hot"), Err(_)));
        assert!(matches!(parse_temperature("12.5K"), Err(_)));
    }
}
