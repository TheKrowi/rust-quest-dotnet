// modules1 · Modules and visibility
//
// 🟦 C#    namespace Bank { public class Account { private long balance; internal static string AuditLog(...) } }
// 🦀 Rust  mod bank { pub struct Account { balance_cents: i64 } pub(crate) fn audit_log(...) }
//
// A `mod` is Rust's namespace, and the big difference with C# is the default:
// EVERYTHING is private to its module unless you mark it `pub`. Even code in
// the same file, outside the module, can't use private items.
//   (nothing)    private: only this module and its child modules see it
//   pub(crate)   visible in this whole crate (project), like C#'s `internal`
//   pub          visible everywhere, like `public`
// Struct fields are private separately: a `pub struct` can still keep its fields
// hidden, so the only way to build one is through a pub constructor function.
//
// ✅ Make it compile by exposing what's needed, and no more: keep the fields private.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

mod bank {
    pub struct Account {
        owner: String,
        balance_cents: i64,
    }

    impl Account {
        fn new(owner: &str) -> Account {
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

    fn audit_log(message: &str) -> String {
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
