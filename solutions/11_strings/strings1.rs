// strings1 · String and &str (reference solution)

/// "Ada Lovelace" -> "A.L."
pub fn initials(full_name: &str) -> String {
    let mut result = String::new();
    for word in full_name.split_whitespace() {
        result.push(word.chars().next().unwrap());
        result.push('.');
    }
    result
}

/// "hello" -> "hello!"
pub fn exclaim(text: &str) -> String {
    format!("{text}!")
}

/// Appends " (edited)" to the text, in place.
pub fn mark_edited(text: &mut String) {
    text.push_str(" (edited)");
}

fn main() {
    println!("{}", initials("Grace Brewster Hopper"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_initials() {
        assert_eq!(initials("Ada Lovelace"), "A.L.");
        assert_eq!(initials("grace brewster hopper"), "g.b.h.");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn exclaims() {
        assert_eq!(exclaim("hello"), "hello!");
    }

    #[test]
    fn edits_in_place() {
        let mut text = String::from("Hello");
        mark_edited(&mut text);
        assert_eq!(text, "Hello (edited)");
    }
}
