// macros3 · The Guard Clause Macro (reference solution)

macro_rules! ensure {
    ($condition:expr, $($message:tt)+) => {
        if !($condition) {
            return Err(format!($($message)+));
        }
    };
    ($condition:expr $(,)?) => {
        if !($condition) {
            return Err(format!("check failed: {}", stringify!($condition)));
        }
    };
}

pub fn register(name: &str, age: u32) -> Result<String, String> {
    ensure!(!name.trim().is_empty(), "name is required");
    ensure!(age >= 18);
    ensure!(age <= 130, "age {} is not realistic", age);
    Ok(format!("welcome, {name}"))
}

pub fn withdraw(balance_cents: u32, amount_cents: u32) -> Result<u32, String> {
    ensure!(amount_cents > 0);
    ensure!(
        amount_cents <= balance_cents,
        "insufficient funds: balance {}, requested {}",
        balance_cents,
        amount_cents
    );
    Ok(balance_cents - amount_cents)
}

fn main() {
    println!("{:?}", register("Ferris", 17));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lets_valid_input_through() {
        assert_eq!(register("Ada", 36), Ok("welcome, Ada".to_string()));
        assert_eq!(withdraw(1000, 250), Ok(750));
    }

    #[test]
    fn uses_the_message() {
        assert_eq!(register("   ", 30), Err("name is required".to_string()));
        assert_eq!(register("Ada", 200), Err("age 200 is not realistic".to_string()));
        assert_eq!(
            withdraw(100, 250),
            Err("insufficient funds: balance 100, requested 250".to_string())
        );
    }

    #[test]
    fn falls_back_to_the_condition_text() {
        assert_eq!(register("Ada", 17), Err("check failed: age >= 18".to_string()));
        assert_eq!(withdraw(100, 0), Err("check failed: amount_cents > 0".to_string()));
    }
}
