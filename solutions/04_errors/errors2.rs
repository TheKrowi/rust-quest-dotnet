// errors2 · Result instead of exceptions (reference solution)

use std::num::ParseIntError;

pub fn sum_csv(line: &str) -> Result<i64, ParseIntError> {
    let mut total = 0;
    for part in line.split(',') {
        let n: i64 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

pub fn parse_size(text: &str) -> Result<(u32, u32), String> {
    let (w, h) = text
        .split_once('x')
        .ok_or_else(|| format!("expected WIDTHxHEIGHT, got {text:?}"))?;
    let w: u32 = w.trim().parse().map_err(|_| format!("bad width {w:?}"))?;
    let h: u32 = h.trim().parse().map_err(|_| format!("bad height {h:?}"))?;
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
