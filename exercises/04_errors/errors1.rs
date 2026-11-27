// errors1 · Option instead of null
//
// 🟦 C#    User? FindUser(int id) => users.FirstOrDefault(u => u.Id == id);
//          var domain = FindUser(1)?.Email?.Split('@')[1];
//          var name = FindUser(9)?.Name ?? "<unknown>";
// 🦀 Rust  fn find_user(...) -> Option<&User>
//          Option<T> is either Some(value) or None. There is no null, so the
//          compiler forces you to handle "nothing" before you can use the value.
//
// The C# operators map neatly:
//   ?.   ->  `?` inside a function that returns Option (return None early)
//            or .map(...) / .and_then(...)
//   ??   ->  .unwrap_or(default) / .unwrap_or_else(|| default)
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub struct User {
    pub id: u32,
    pub name: String,
    pub email: Option<String>,
}

/// The user with this id, if any.
pub fn find_user(users: &[User], id: u32) -> Option<&User> {
    todo!()
}

/// The part after '@' of the user's email. None if the user doesn't exist,
/// has no email, or the email has no '@'.
pub fn email_domain(users: &[User], id: u32) -> Option<String> {
    todo!()
}

/// The user's name, or "<unknown>".
pub fn display_name(users: &[User], id: u32) -> String {
    todo!()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    fn users() -> Vec<User> {
        vec![
            User { id: 1, name: "Ada".into(), email: Some("ada@engine.org".into()) },
            User { id: 2, name: "Linus".into(), email: None },
            User { id: 3, name: "Grace".into(), email: Some("not-an-email".into()) },
        ]
    }

    #[test]
    fn finds_users() {
        let users = users();
        assert_eq!(find_user(&users, 2).map(|u| u.name.as_str()), Some("Linus"));
        assert!(find_user(&users, 9).is_none());
    }

    #[test]
    fn email_domains() {
        let users = users();
        assert_eq!(email_domain(&users, 1), Some("engine.org".to_string()));
        assert_eq!(email_domain(&users, 2), None);
        assert_eq!(email_domain(&users, 3), None);
        assert_eq!(email_domain(&users, 9), None);
    }

    #[test]
    fn display_names() {
        let users = users();
        assert_eq!(display_name(&users, 1), "Ada");
        assert_eq!(display_name(&users, 9), "<unknown>");
    }
}
