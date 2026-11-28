// macros3 · 👹 BOSS: The Guard Clause Macro
//
// 🟦 C#    if (string.IsNullOrWhiteSpace(name)) return Result.Fail("name is required");
//          if (age < 18) return Result.Fail($"check failed: {nameof(age)} >= 18");
// 🦀 Rust  ensure!(!name.trim().is_empty(), "name is required");
//          ensure!(age >= 18);
//
// Guard clauses everywhere get repetitive. Write an `ensure!` macro that returns
// early with an Err when its condition is false:
//
//   ensure!(condition, "message with {} placeholders", args...)
//       -> if !condition { return Err(format!("message ...", args...)); }
//
//   ensure!(condition)
//       -> if !condition { return Err(format!("check failed: {}", <the condition's source code>)); }
//
// The magic ingredient for the second form is stringify!(...): a built-in macro
// that turns code into a string literal at compile time. stringify!(age >= 18)
// is "age >= 18". (Like C#'s CallerArgumentExpression attribute.)
//
// A macro can `return` from the function it's used in, because it expands to
// code right there. That's something a normal function can't do for you.
//
// Tip: put the rule with the message first. Match the message and its arguments
// as $($message:tt)+ ("one or more tokens") and pass them straight to format!.
//
// ✅ Replace the placeholder macro so the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Placeholder: accepts anything and does nothing. Replace it with real rules.
macro_rules! ensure {
    ($($anything:tt)*) => {};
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
