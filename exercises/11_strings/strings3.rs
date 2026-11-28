// strings3 · 👹 BOSS: The Slug Generator
//
// Blog engines and CMSes turn a title into a URL "slug":
//   "  Hello, Wörld!  Rust 2026 "  ->  "hello-wörld-rust-2026"
//
// 🟦 C#    Regex.Replace(title.ToLowerInvariant(), "[^a-z0-9]+", "-").Trim('-')
// 🦀 Rust  No regex in the standard library, but walking the chars is easy:
//            for c in title.chars() { if c.is_alphanumeric() { ... } else { ... } }
//
// slugify rules:
//   - letters and digits are kept, lower-cased (any language: ö stays ö)
//   - every run of other characters becomes ONE dash
//   - no dashes at the start or the end
//
// title_case rules:
//   - the first character of every space-separated word is upper-cased
//   "élan vital" -> "Élan Vital"
//
// Careful: c.to_lowercase() and c.to_uppercase() return an *iterator* of chars,
// not a char, because some characters change length (German ß upper-cases to "SS").
// Push them all: `result.extend(c.to_lowercase())`.
//
// ✅ Replace the todo!()s and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub fn slugify(title: &str) -> String {
    todo!()
}

pub fn title_case(text: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", slugify("Rust Quest for .NET Developers"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies() {
        assert_eq!(slugify("Hello World"), "hello-world");
        assert_eq!(slugify("  Hello, Wörld!  Rust 2026 "), "hello-wörld-rust-2026");
        assert_eq!(slugify("C# → Rust"), "c-rust");
    }

    #[test]
    fn slugifies_nothing_into_nothing() {
        assert_eq!(slugify("---"), "");
        assert_eq!(slugify(""), "");
    }

    #[test]
    fn title_cases() {
        assert_eq!(title_case("the rust book"), "The Rust Book");
        assert_eq!(title_case("élan vital"), "Élan Vital");
        assert_eq!(title_case(""), "");
    }
}
