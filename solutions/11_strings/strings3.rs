// strings3 · The Slug Generator (reference solution)

pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    let mut separator_pending = false;
    for c in title.chars() {
        if c.is_alphanumeric() {
            if separator_pending && !slug.is_empty() {
                slug.push('-');
            }
            separator_pending = false;
            slug.extend(c.to_lowercase());
        } else {
            separator_pending = true;
        }
    }
    slug
}

pub fn title_case(text: &str) -> String {
    let mut result = String::new();
    let mut at_word_start = true;
    for c in text.chars() {
        if at_word_start {
            result.extend(c.to_uppercase());
        } else {
            result.push(c);
        }
        at_word_start = c == ' ';
    }
    result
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
