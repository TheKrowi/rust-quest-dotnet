// testing1 · Assertions and should_panic
//
// 🟦 C#    [Fact] public void SplitsEvenly() => Assert.Equal(300, SplitBill(900, 3));
//          [Fact] public void RefusesZero() => Assert.Throws<ArgumentException>(() => SplitBill(1, 0));
// 🦀 Rust  #[test] fn splits_evenly() { assert_eq!(split_bill(900, 3), 300); }
//          #[test] #[should_panic(expected = "...")] fn refuses_zero() { split_bill(1, 0); }
//
// Tests are ordinary functions marked #[test], usually in a `mod tests` at the
// bottom of the file, marked #[cfg(test)] so they're only compiled for testing.
// Being inside the module, they can even test private functions.
//   assert!(cond)                 Assert.True
//   assert_eq!(left, right)       Assert.Equal (shows both values on failure)
//   assert_ne!(left, right)       Assert.NotEqual
//   any of them + a message:      assert_eq!(a, b, "while checking {}", x)
//   #[should_panic(expected = "part of the message")]   Assert.Throws
//   #[ignore]                     Skip (run it with: cargo test -- --ignored)
// A test passes if it returns without panicking. A failing assert! panics.
//
// ✅ This time the code is fine: fix the TESTS so they pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// Splits a bill evenly, in whole cents (rounding down). Panics for 0 people.
pub fn split_bill(total_cents: u32, people: u32) -> u32 {
    assert!(people > 0, "cannot split a bill between 0 people");
    total_cents / people
}

fn main() {
    println!("{} cents each", split_bill(1000, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_evenly() {
        assert_eq!(split_bill(900, 3), 300);
    }

    #[test]
    fn rounds_down() {
        // A third of 1000 cents is 333.33... and integer division rounds down.
        assert_eq!(split_bill(1000, 3), 334, "a third of 1000 cents");
    }

    // TODO: split_bill is SUPPOSED to panic here. Tell the test harness that a
    // panic is the expected outcome, and which message it should contain.
    #[test]
    fn refuses_zero_people() {
        split_bill(1000, 0);
    }
}
