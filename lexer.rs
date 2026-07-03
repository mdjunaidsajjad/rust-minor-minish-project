
use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Token {
    Word(String),
    Pipe,
    Lt,
    Gt,
}
pub fn lex(input: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = input.chars().peekable();

    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
            continue;
        }

        match c {
            '|' => {
                chars.next();
                tokens.push(Token::Pipe);
            }
            '<' => {
                chars.next();
                tokens.push(Token::Lt);
            }
            '>' => {
                chars.next();
                tokens.push(Token::Gt);
            }
            _ => {
                let word = lex_word(&mut chars)?;
                tokens.push(Token::Word(word));
            }
        }
    }

    Ok(tokens)
}
fn lex_word(chars: &mut Peekable<Chars<'_>>) -> Result<String, String> {
    let mut word = String::new();

    loop {
        match chars.peek() {
            None => break,
            Some(&c) if c.is_whitespace() || c == '|' || c == '<' || c == '>' => break,
            Some(&quote) if quote == '"' || quote == '\'' => {
                chars.next(); 
                loop {
                    match chars.next() {
                        None => return Err("minish: unterminated quote".to_string()),
                        Some(c2) if c2 == quote => break,
                        Some(c2) => word.push(c2),
                    }
                }
            }
            Some(&c) => {
                word.push(c);
                chars.next();
            }
        }
    }

    Ok(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(tokens: &[Token]) -> Vec<String> {
        tokens
            .iter()
            .filter_map(|t| match t {
                Token::Word(w) => Some(w.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn whitespace_collapsing() {
        let t = lex("echo one two   three").unwrap();
        assert_eq!(words(&t), vec!["echo", "one", "two", "three"]);
    }

    #[test]
    fn quoting_preserves_internal_spaces() {
        let t = lex(r#"echo "a  b" 'c  d'"#).unwrap();
        assert_eq!(words(&t), vec!["echo", "a  b", "c  d"]);
    }

    #[test]
    fn operators_are_literal_inside_quotes() {
        let t = lex(r#"echo "a|b<c>d""#).unwrap();
        assert_eq!(words(&t), vec!["echo", "a|b<c>d"]);
    }

    #[test]
    fn pipes_and_redirection_operators_are_tokenized() {
        let t = lex(r#"ls -l | grep ".rs" | wc -l"#).unwrap();
        assert_eq!(
            t,
            vec![
                Token::Word("ls".into()),
                Token::Word("-l".into()),
                Token::Pipe,
                Token::Word("grep".into()),
                Token::Word(".rs".into()),
                Token::Pipe,
                Token::Word("wc".into()),
                Token::Word("-l".into()),
            ]
        );
    }

    #[test]
    fn redirection_operators_tokenize_separately() {
        let t = lex("sort < names.txt > sorted.txt").unwrap();
        assert_eq!(
            t,
            vec![
                Token::Word("sort".into()),
                Token::Lt,
                Token::Word("names.txt".into()),
                Token::Gt,
                Token::Word("sorted.txt".into()),
            ]
        );
    }

    #[test]
    fn unterminated_quote_errors_instead_of_panicking() {
        assert!(lex("echo \"unterminated").is_err());
        assert!(lex("echo 'unterminated").is_err());
    }

    #[test]
    fn quote_concatenation_glues_into_one_word() {
        let t = lex(r#"a"b c"d"#).unwrap();
        assert_eq!(words(&t), vec!["ab cd"]);
    }

    #[test]
    fn empty_input_yields_no_tokens() {
        assert_eq!(lex("").unwrap(), vec![]);
        assert_eq!(lex("   ").unwrap(), vec![]);
    }
}
