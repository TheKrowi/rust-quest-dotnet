// errors2 · Result instead of exceptions
//
// 🟦 C#    int n = int.Parse(part);   // throws FormatException; nothing in the
//                                     // signature warns the caller
// 🦀 Rust  let n: i64 = part.parse()?;  // parse returns Result<i64, ParseIntError>
//
// Result<T, E> is either Ok(value) or Err(error), and it's part of the
// function signature. The `?` operator means "if this is an Err, return it from
// my function right now". It's the explicit, visible version of letting an
// exception bubble up.
//
// Handy converters:
//   option.ok_or_else(|| err)   Option -> Result (None becomes Err)
//   result.map_err(|e| ...)     swap in your own error type or message
//
// ✅ Make it compile and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::num::ParseIntError;

/// "1, 2,3" -> Ok(6). Any part that isn't a number makes the whole thing an Err.
pub fn sum_csv(line: &str) -> Result<i64, ParseIntError> {
    let mut total = 0;
    for part in line.split(',') {
        let n: i64 = part.trim().parse();
        total += n;
    }
    Ok(total)
}

/// "3x4" -> Ok((3, 4)). Spaces around the numbers are fine: " 10 x 2 ".
/// Return an Err with a helpful message (your choice of wording) when:
///   - there's no 'x'
///   - either side isn't a valid u32
pub fn parse_size(text: &str) -> Result<(u32, u32), String> {
    let (w, h) = text.split_once('x');
    let w: u32 = w.parse();
    let h: u32 = h.parse();
    Ok((w, h))
}

fn main() {
    match parse_size("3by4") {
        Ok((w, h)) => println!("{w} by {h}"),
        Err(message) => println!("oops: {message}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_csv("1, 2,3"), Ok(6));
        assert_eq!(sum_csv("-5"), Ok(-5));
        assert!(sum_csv("1,x,3").is_err());
    }

    #[test]
    fn parses_sizes() {
        assert_eq!(parse_size("3x4"), Ok((3, 4)));
        assert_eq!(parse_size(" 10 x 2 "), Ok((10, 2)));
    }

    #[test]
    fn rejects_bad_sizes() {
        assert!(parse_size("34").is_err());
        assert!(parse_size("ax4").is_err());
        assert!(parse_size("3x-4").is_err());
    }
}
