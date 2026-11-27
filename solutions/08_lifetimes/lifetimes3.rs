// lifetimes3 · The Zero-Copy Tokenizer (reference solution)

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    Number(i64),
    Ident(&'a str),
    Op(char),
}

pub fn tokenize(input: &str) -> Result<Vec<Token<'_>>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.char_indices().peekable();

    while let Some(&(start, c)) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c.is_ascii_digit() {
            let mut end = start;
            while let Some(&(i, d)) = chars.peek() {
                if !d.is_ascii_digit() {
                    break;
                }
                end = i + d.len_utf8();
                chars.next();
            }
            let number = input[start..end].parse::<i64>().map_err(|e| e.to_string())?;
            tokens.push(Token::Number(number));
        } else if c.is_alphabetic() || c == '_' {
            let mut end = start;
            while let Some(&(i, d)) = chars.peek() {
                if !(d.is_alphanumeric() || d == '_') {
                    break;
                }
                end = i + d.len_utf8();
                chars.next();
            }
            tokens.push(Token::Ident(&input[start..end]));
        } else if c == '+' || c == '-' {
            tokens.push(Token::Op(c));
            chars.next();
        } else {
            return Err(format!("unexpected '{c}' at {start}"));
        }
    }
    Ok(tokens)
}

fn operand(token: Option<&Token<'_>>, vars: &HashMap<&str, i64>) -> Result<i64, String> {
    match token {
        Some(Token::Number(n)) => Ok(*n),
        Some(Token::Ident(name)) => vars
            .get(name)
            .copied()
            .ok_or_else(|| format!("unknown variable '{name}'")),
        Some(other) => Err(format!("expected a value, found {other:?}")),
        None => Err("unexpected end of input".to_string()),
    }
}

pub fn eval(tokens: &[Token<'_>], vars: &HashMap<&str, i64>) -> Result<i64, String> {
    let mut iter = tokens.iter();
    let mut total = operand(iter.next(), vars)?;
    while let Some(token) = iter.next() {
        let Token::Op(op) = token else {
            return Err(format!("expected an operator, found {token:?}"));
        };
        let value = operand(iter.next(), vars)?;
        total = if *op == '+' { total + value } else { total - value };
    }
    Ok(total)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes() {
        assert_eq!(
            tokenize("x1 + 42 - y").unwrap(),
            vec![
                Token::Ident("x1"),
                Token::Op('+'),
                Token::Number(42),
                Token::Op('-'),
                Token::Ident("y"),
            ]
        );
        assert_eq!(tokenize("_tmp+7").unwrap(), vec![Token::Ident("_tmp"), Token::Op('+'), Token::Number(7)]);
        assert_eq!(tokenize("   ").unwrap(), Vec::<Token>::new());
    }

    #[test]
    fn rejects_unknown_characters() {
        assert_eq!(tokenize("a # b"), Err("unexpected '#' at 2".to_string()));
    }

    #[test]
    fn tokens_borrow_from_the_input() {
        let source = String::from("width + 1");
        let tokens = tokenize(&source).unwrap();
        if let Token::Ident(name) = &tokens[0] {
            // Same memory as `source`, not a copy:
            assert_eq!(name.as_ptr(), source.as_ptr());
        } else {
            panic!("expected an identifier first");
        }
    }

    #[test]
    fn evaluates() {
        let vars = HashMap::from([("x1", 10), ("y", 2)]);
        assert_eq!(eval(&tokenize("x1 + 42 - y").unwrap(), &vars), Ok(50));
        assert_eq!(eval(&tokenize("7").unwrap(), &vars), Ok(7));
    }

    #[test]
    fn reports_evaluation_errors() {
        let vars = HashMap::from([("x", 1)]);
        assert_eq!(eval(&tokenize("z + 1").unwrap(), &vars), Err("unknown variable 'z'".to_string()));
        assert!(eval(&tokenize("1 +").unwrap(), &vars).is_err());
        assert!(eval(&tokenize("1 2").unwrap(), &vars).is_err());
        assert!(eval(&tokenize("").unwrap(), &vars).is_err());
    }
}
