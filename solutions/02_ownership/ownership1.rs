// ownership1 · Moves (reference solution)

// `&[String]` (a slice) accepts a borrowed Vec<String>, an array, or part of either.
pub fn total_length(words: &[String]) -> usize {
    let mut total = 0;
    for word in words {
        total += word.len();
    }
    total
}

pub fn report() -> String {
    let words = vec![String::from("borrow"), String::from("checker")];
    let total = total_length(&words);
    format!("{} words, {} letters", words.len(), total)
}

// `&str` is a borrowed view of string data: the idiomatic parameter type for text.
pub fn shout(text: &str) -> String {
    text.to_uppercase() + "!"
}

pub fn echo() -> String {
    let message = String::from("hello");
    let loud = shout(&message);
    format!("{message} -> {loud}")
}

fn main() {
    println!("{}", report());
    println!("{}", echo());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports() {
        assert_eq!(report(), "2 words, 13 letters");
    }

    #[test]
    fn echoes() {
        assert_eq!(echo(), "hello -> HELLO!");
    }
}
