// strings1 · String and &str
//
// 🟦 C#    string name = "Ada";                       // one string type
//          var sb = new StringBuilder(); sb.Append('A');
// 🦀 Rust  let name: &str = "Ada";                    // a borrowed view of text
//          let mut s = String::new(); s.push('A');   // an owned, growable buffer
//
// Rust has two main string types:
//   String   owns its text and can grow (push, push_str). Think string and
//            StringBuilder in one.
//   &str     borrows text that someone else owns: a String, or a literal
//            baked into the program.
// Take &str as a parameter (it accepts both), return String when you build new text.
// Converting: "text".to_string() or String::from("text") gives a String;
// &my_string gives a &str.
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

/// "Ada Lovelace" -> "A.L."
pub fn initials(full_name: &str) -> String {
    let mut result = "";
    for word in full_name.split_whitespace() {
        result.push(word.chars().next().unwrap());
        result.push('.');
    }
    result
}

/// "hello" -> "hello!"
pub fn exclaim(text: &str) -> String {
    text + "!"
}

/// Appends " (edited)" to the text, in place.
pub fn mark_edited(text: &mut String) {
    text = text + " (edited)";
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
