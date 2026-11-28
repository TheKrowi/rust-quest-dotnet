// modules1 · Modules and visibility (reference solution)

mod bank {
    pub struct Account {
        owner: String,
        balance_cents: i64,
    }

    impl Account {
        pub fn new(owner: &str) -> Account {
            Account {
                owner: owner.to_string(),
                balance_cents: 0,
            }
        }

        pub fn deposit(&mut self, cents: i64) {
            self.balance_cents += cents;
        }

        pub fn balance(&self) -> i64 {
            self.balance_cents
        }

        pub fn owner(&self) -> &str {
            &self.owner
        }
    }

    pub(crate) fn audit_log(message: &str) -> String {
        format!("[audit] {message}")
    }
}

pub fn open_account(owner: &str) -> bank::Account {
    bank::Account::new(owner)
}

pub fn log(message: &str) -> String {
    bank::audit_log(message)
}

fn main() {
    let mut account = open_account("Ada");
    account.deposit(1500);
    println!("{} has {} cents", account.owner(), account.balance());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_accounts() {
        let mut account = open_account("Ada");
        account.deposit(1500);
        account.deposit(250);
        assert_eq!(account.owner(), "Ada");
        assert_eq!(account.balance(), 1750);
    }

    #[test]
    fn logs() {
        assert_eq!(log("opened"), "[audit] opened");
    }
}
