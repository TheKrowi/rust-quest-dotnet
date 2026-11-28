// testing3 · 👹 BOSS: Catch the Mutants
//
// How do you know your tests are any good? Mutation testing (Stryker in .NET,
// cargo-mutants in Rust) makes small changes ("mutants") to the code and checks
// that at least one test fails for each. A mutant that survives means you're
// missing a test.
//
// Here the function is correct, and three mutants are written out for you
// below. Your job: fill `cases()` with test cases (weight, express, expected cents)
// so that:
//   1. every case is correct for the REAL shipping_cost, and
//   2. every mutant gets at least one case wrong (it is "caught").
//
// The rules (read them carefully: each mutant breaks one of them):
//   - up to and including 1000 grams: 500 cents
//   - every started extra 1000 grams: +200 cents
//       1001 g -> 700    2000 g -> 700    2001 g -> 900
//   - express shipping doubles the price
//
// Tip: the boundaries are where bugs live. And some cases can't tell a mutant
// apart from the real thing: think about which inputs would.
//
// ✅ Add cases until all the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// The real, correct shipping cost in cents.
pub fn shipping_cost(weight_grams: u32, express: bool) -> u32 {
    let extra_kilos = weight_grams.saturating_sub(1000).div_ceil(1000);
    let cost = 500 + 200 * extra_kilos;
    if express { cost * 2 } else { cost }
}

/// YOUR TEST CASES: (weight in grams, express?, expected cost in cents)
fn cases() -> Vec<(u32, bool, u32)> {
    vec![
        // (500, false, 500),   <- an example of the format; add your own
    ]
}

/// Three subtly wrong versions, like the bugs a colleague might introduce.
mod mutants {
    /// Treats exactly 1000 grams as already "extra".
    pub fn boundary(weight_grams: u32, express: bool) -> u32 {
        let extra_kilos = weight_grams.saturating_sub(999).div_ceil(1000);
        let cost = 500 + 200 * extra_kilos;
        if express { cost * 2 } else { cost }
    }

    /// Adds a fixed 500 for express instead of doubling.
    pub fn express_adds(weight_grams: u32, express: bool) -> u32 {
        let extra_kilos = weight_grams.saturating_sub(1000).div_ceil(1000);
        let cost = 500 + 200 * extra_kilos;
        if express { cost + 500 } else { cost }
    }

    /// Rounds extra kilos down instead of counting every started kilo.
    pub fn rounds_down(weight_grams: u32, express: bool) -> u32 {
        let extra_kilos = weight_grams.saturating_sub(1000) / 1000;
        let cost = 500 + 200 * extra_kilos;
        if express { cost * 2 } else { cost }
    }
}

fn main() {
    println!("1500 g, express: {} cents", shipping_cost(1500, true));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Does at least one case give a different answer than the mutant?
    fn caught(mutant: fn(u32, bool) -> u32) -> bool {
        cases()
            .iter()
            .any(|&(weight, express, expected)| mutant(weight, express) != expected)
    }

    #[test]
    fn your_cases_match_the_real_rules() {
        assert!(!cases().is_empty(), "add some test cases to cases()");
        for (weight, express, expected) in cases() {
            assert_eq!(
                shipping_cost(weight, express),
                expected,
                "your case ({weight}, {express}) expects the wrong price"
            );
        }
    }

    #[test]
    fn catches_the_boundary_mutant() {
        assert!(caught(mutants::boundary), "no case catches the bug at exactly 1000 g");
    }

    #[test]
    fn catches_the_express_mutant() {
        assert!(caught(mutants::express_adds), "no case catches express adding instead of doubling");
    }

    #[test]
    fn catches_the_rounding_mutant() {
        assert!(caught(mutants::rounds_down), "no case catches rounding the extra kilos down");
    }
}
