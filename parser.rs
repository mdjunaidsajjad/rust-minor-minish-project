
use crate::lexer::Token;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cmd {
    pub argv: Vec<String>,          
    pub stdin_from: Option<String>, 
    pub stdout_to: Option<String>,  
}

impl Cmd {
    fn empty() -> Self {
        Cmd {
            argv: Vec::new(),
            stdin_from: None,
            stdout_to: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pipeline {
    pub commands: Vec<Cmd>,
}

pub fn parse(tokens: Vec<Token>) -> Result<Pipeline, String> {
    let mut commands = Vec::new();
    let mut current = Cmd::empty();
    let mut iter = tokens.into_iter().peekable();

    while let Some(tok) = iter.next() {
        match tok {
            Token::Word(w) => current.argv.push(w),
            Token::Lt => current.stdin_from = Some(expect_filename(&mut iter, '<')?),
            Token::Gt => current.stdout_to = Some(expect_filename(&mut iter, '>')?),
            Token::Pipe => {
                if current.argv.is_empty() {
                    return Err("minish: syntax error: empty command in pipeline".to_string());
                }
                commands.push(std::mem::replace(&mut current, Cmd::empty()));
            }
        }
    }

    if current.argv.is_empty() {
        return Err("minish: syntax error: empty command".to_string());
    }
    commands.push(current);

    Ok(Pipeline { commands })
}

fn expect_filename(
    iter: &mut std::iter::Peekable<std::vec::IntoIter<Token>>,
    op: char,
) -> Result<String, String> {
    match iter.next() {
        Some(Token::Word(w)) => Ok(w),
        _ => Err(format!(
            "minish: syntax error: expected filename after '{}'",
            op
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lex;

    fn parse_str(s: &str) -> Result<Pipeline, String> {
        parse(lex(s).unwrap())
    }

    #[test]
    fn single_command() {
        let p = parse_str("echo hi there").unwrap();
        assert_eq!(p.commands.len(), 1);
        assert_eq!(p.commands[0].argv, vec!["echo", "hi", "there"]);
        assert_eq!(p.commands[0].stdin_from, None);
        assert_eq!(p.commands[0].stdout_to, None);
    }

    #[test]
    fn three_stage_pipeline() {
        let p = parse_str("a | b | c -x").unwrap();
        assert_eq!(p.commands.len(), 3);
        assert_eq!(p.commands[0].argv, vec!["a"]);
        assert_eq!(p.commands[1].argv, vec!["b"]);
        assert_eq!(p.commands[2].argv, vec!["c", "-x"]);
    }

    #[test]
    fn redirection_both_ends() {
        let p = parse_str("sort < names.txt > sorted.txt").unwrap();
        assert_eq!(p.commands[0].argv, vec!["sort"]);
        assert_eq!(p.commands[0].stdin_from, Some("names.txt".to_string()));
        assert_eq!(p.commands[0].stdout_to, Some("sorted.txt".to_string()));
    }

    #[test]
    fn empty_stage_in_pipeline_is_an_error() {
        assert!(parse_str("ls | | wc").is_err());
    }

    #[test]
    fn dangling_redirection_is_an_error() {
        assert!(parse_str("cat >").is_err());
        assert!(parse_str("< file").is_err());
    }

    #[test]
    fn empty_input_is_an_error() {
        assert!(parse_str("").is_err());
    }
}
