use peekmore::{PeekMore, PeekMoreIterator};
use std::str::Chars;

use crate::Location;

pub mod error;
pub mod token;
pub use error::LexerError;
pub use token::{Keyword, Token, TokenKind};

#[derive(Debug, Clone)]
pub(crate) struct Lexer<'a> {
    source: PeekMoreIterator<Chars<'a>>,
    current_location: Location,
    start_location: Location,
    buffer: String,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(source: &'a str) -> Self {
        Self {
            source: source.chars().peekmore(),
            current_location: Location::default(),
            start_location: Location::default(),
            buffer: String::new(),
        }
    }

    pub fn scan_token(&mut self) -> Result<Token, LexerError> {
        // Skip whitespace and clear the buffer
        self.buffer.clear();
        self.skip_whitespace();
        self.buffer.clear();

        self.start_location = self.current_location;
        if let Some(x) = self.advance() {
            let kind = match x {
                '~' => TokenKind::Tilde,
                ',' => TokenKind::Comma,
                ':' => TokenKind::Colon,
                '@' => TokenKind::At,
                '\n' => TokenKind::Newline,
                x if is_literal_start(x) => self.scan_literal_or_keyword(),
                _ => return Err(LexerError::UnexpectedCharacter(self.current_location, x)),
            };
            Ok(build_token(kind, self.start_location, &self.buffer))
        } else {
            Ok(Token::new(TokenKind::Eof, self.start_location, None))
        }
    }

    fn advance(&mut self) -> Option<char> {
        let res = self.source.next();
        if let Some(x) = res {
            self.buffer.push(x);
            if x == '\n' {
                self.current_location.line += 1;
                self.current_location.column = 1;
            } else {
                self.current_location.column += 1;
            }
        }
        res
    }

    fn skip_whitespace(&mut self) {
        while let Some(x) = self.source.peek() {
            match *x {
                ' ' | '\t' => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn scan_literal_or_keyword(&mut self) -> TokenKind {
        while let Some(x) = self.source.peek() {
            if x.is_whitespace()
                && let Some(k) = keyword_for_lexeme(&self.buffer)
            {
                return TokenKind::Keyword(k);
            } else if *x != '\n' && *x != ':' && *x != ',' && *x != '~' && *x != '@' {
                self.advance();
            } else {
                break;
            }
        }

        match self.buffer.to_lowercase().as_str() {
            "recipe" => TokenKind::Keyword(Keyword::Recipe),
            _ => TokenKind::Literal,
        }
    }
}

fn is_literal_start(x: char) -> bool {
    x.is_alphanumeric() || (!x.is_ascii() && !x.is_whitespace() && !x.is_control())
}

fn keyword_for_lexeme(lexeme: &str) -> Option<Keyword> {
    match lexeme.to_lowercase().as_str() {
        "recipe" => Some(Keyword::Recipe),
        _ => None,
    }
}

fn build_token(kind: TokenKind, location: Location, lexeme: &str) -> Token {
    match kind {
        TokenKind::Newline => Token::new(kind, location, Some(lexeme.to_owned())),
        _ => Token::new(kind, location, Some(lexeme.trim().to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_scan_token_returns_eof_at_end_of_input() {
        let mut lexer = Lexer::new("");
        let token = lexer.scan_token().unwrap();
        assert_eq!(token.kind, TokenKind::Eof);
        assert_eq!(token.location, Location { line: 1, column: 1 });
        assert_eq!(token.lexeme, "");
    }

    #[test]
    fn test_scan_token_skips_whitespace() {
        let mut lexer = Lexer::new("  ,");
        let token = lexer.scan_token().unwrap();
        assert_eq!(token.kind, TokenKind::Comma);
        assert_eq!(token.location, Location { line: 1, column: 3 });
        assert_eq!(token.lexeme, ",");
    }

    #[test]
    fn test_scan_token_returns_unexpected_character_error_for_unknown_characters() {
        let mut lexer = Lexer::new("?");
        let res = lexer.scan_token();
        assert!(matches!(res, Err(LexerError::UnexpectedCharacter(_, '?'))));
    }

    #[test]
    fn test_scan_token_advances_line_when_newline_is_encountered() {
        let mut lexer = Lexer::new("\n,");
        let newline_token = lexer.scan_token().unwrap();
        assert_eq!(newline_token.kind, TokenKind::Newline);
        assert_eq!(newline_token.location, Location { line: 1, column: 1 });

        let other_token = lexer.scan_token().unwrap();
        assert_eq!(other_token.kind, TokenKind::Comma);
        assert_eq!(other_token.location, Location { line: 2, column: 1 });
    }

    #[test]
    fn test_scan_token_parses_single_char_tokens() {
        let mut lexer = Lexer::new("~,@:\n");
        let tokens = vec![
            Token::new(
                TokenKind::Tilde,
                Location { line: 1, column: 1 },
                Some("~".to_owned()),
            ),
            Token::new(
                TokenKind::Comma,
                Location { line: 1, column: 2 },
                Some(",".to_owned()),
            ),
            Token::new(
                TokenKind::At,
                Location { line: 1, column: 3 },
                Some("@".to_owned()),
            ),
            Token::new(
                TokenKind::Colon,
                Location { line: 1, column: 4 },
                Some(":".to_owned()),
            ),
            Token::new(
                TokenKind::Newline,
                Location { line: 1, column: 5 },
                Some("\n".to_owned()),
            ),
        ];
        for token in tokens {
            assert_eq!(lexer.scan_token().unwrap(), token);
        }
    }

    #[test]
    fn test_scan_token_parses_literal_tokens() {
        let mut lexer = Lexer::new("  hello world :");
        let token = lexer.scan_token().unwrap();
        assert_eq!(
            token,
            Token {
                kind: TokenKind::Literal,
                lexeme: "hello world".to_owned(),
                location: Location { line: 1, column: 3 },
            }
        );
    }

    #[test]
    fn test_scan_token_parses_case_insensitive_keyword_tokens() {
        let mut lexer = Lexer::new("Recipe");
        let token = lexer.scan_token().unwrap();
        assert_eq!(token.kind, TokenKind::Keyword(Keyword::Recipe));
        assert_eq!(token.location, Location { line: 1, column: 1 });
        assert_eq!(token.lexeme, "Recipe");
    }

    #[test]
    fn test_scan_token_parses_literal_tokens_with_emojis() {
        let mut lexer = Lexer::new("🍅 Tomato");
        let token = lexer.scan_token().unwrap();
        assert_eq!(token.kind, TokenKind::Literal);
        assert_eq!(token.lexeme, "🍅 Tomato");
    }
}
