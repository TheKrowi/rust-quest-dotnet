// lifetimes3 · 👹 BOSS: The Zero-Copy Tokenizer
//
// 🟦 C#    record Token(TokenKind Kind, string Text);    // every token allocates a string
//          // (or ReadOnlyMemory<char> if you care, and then the API gets awkward)
// 🦀 Rust  enum Token<'a> { Ident(&'a str), ... }        // tokens point into the input
//
// Parsers are where lifetimes shine: tokens borrow slices of the source text,
// so tokenizing allocates nothing per token, and the compiler guarantees no token
// outlives the input it points into.
//
// Part 1, tokenize. Turn "x1 + 42 - y" into
//     [Ident("x1"), Op('+'), Number(42), Op('-'), Ident("y")]
//   - whitespace separates tokens and is skipped
//   - Number: a run of ASCII digits
//   - Ident: starts with a letter or '_', continues with letters, digits or '_'
//   - Op: '+' or '-'
//   - anything else: Err(format!("unexpected '{c}' at {byte_index}"))
//
// Part 2, eval. Evaluate the tokens left to right with the variables in `vars`:
//   - unknown variable -> Err(format!("unknown variable '{name}'"))
//   - anything that isn't "value (op value)*" -> some Err (wording is up to you)
//
// ✅ Make it compile, replace the todo!()s, and make the tests pass.
// 🏁 Then delete the "I AM NOT DONE" line to claim your XP.

// I AM NOT DONE

use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub enum Token {
    Number(i64),
    Ident(&str),
    Op(char),
}

pub fn tokenize(input: &str) -> Result<Vec<Token>, String> {
    todo!()
}

pub fn eval(tokens: &[Token], vars: &HashMap<&str, i64>) -> Result<i64, String> {
    todo!()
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
