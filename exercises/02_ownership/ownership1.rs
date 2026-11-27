// ownership1 · Moves
//
// 🟦 C#    var words = new List<string> { "borrow", "checker" };
//          var total = TotalLength(words);   // passes a reference; `words` still usable
// 🦀 Rust  let total = total_length(words);  // MOVES the Vec; `words` is gone
//          let total = total_length(&words); // lends it; `words` still usable
//
// In C# the garbage collector tracks who still points at an object. Rust has no
// GC. Instead, every value has exactly ONE owner, and when the owner goes out of
// scope the value is freed (think `using`/Dispose, but for everything, always).
// Passing a value by value hands over ownership, which is called a "move".
// If you only want to *look* at a value, borrow it with `&`.
//
// ✅ Make it compile and make the tests pass, without using `.clone()`.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

pub fn total_length(words: Vec<String>) -> usize {
    let mut total = 0;
    for word in &words {
        total += word.len();
    }
    total
}

pub fn report() -> String {
    let words = vec![String::from("borrow"), String::from("checker")];
    let total = total_length(words);
    format!("{} words, {} letters", words.len(), total)
}

pub fn shout(text: String) -> String {
    text.to_uppercase() + "!"
}

pub fn echo() -> String {
    let message = String::from("hello");
    let loud = shout(message);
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
