mod units {
    pub mod metric {
        pub fn unit() -> &'static str {
            "cm"
        }
    }
    pub mod imperial {
        pub fn unit() -> &'static str {
            "inch"
        }
    }
}

use units::imperial::unit as imperial_unit;
use units::metric::unit;

fn main() {
    println!("{} {}", unit(), imperial_unit());
}
