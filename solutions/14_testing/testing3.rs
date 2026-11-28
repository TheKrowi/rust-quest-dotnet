// testing3 · Catch the Mutants (reference solution)

/// The real, correct shipping cost in cents.
pub fn shipping_cost(weight_grams: u32, express: bool) -> u32 {
    let extra_kilos = weight_grams.saturating_sub(1000).div_ceil(1000);
    let cost = 500 + 200 * extra_kilos;
    if express { cost * 2 } else { cost }
}

/// YOUR TEST CASES: (weight in grams, express?, expected cost in cents)
fn cases() -> Vec<(u32, bool, u32)> {
    vec![
        (500, false, 500),
        (1000, false, 500),  // catches `boundary`: it charges 700
        (1001, false, 700),  // catches `rounds_down`: it charges 500
        (2000, false, 700),
        (2001, false, 900),
        (1500, true, 1400),  // catches `express_adds`: it charges 1200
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
