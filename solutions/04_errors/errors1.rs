// errors1 · Option instead of null (reference solution)

pub struct User {
    pub id: u32,
    pub name: String,
    pub email: Option<String>,
}

pub fn find_user(users: &[User], id: u32) -> Option<&User> {
    users.iter().find(|u| u.id == id)
}

pub fn email_domain(users: &[User], id: u32) -> Option<String> {
    let user = find_user(users, id)?;
    let email = user.email.as_ref()?;
    let (_, domain) = email.split_once('@')?;
    Some(domain.to_string())
}

pub fn display_name(users: &[User], id: u32) -> String {
    find_user(users, id)
        .map(|u| u.name.clone())
        .unwrap_or_else(|| String::from("<unknown>"))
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
