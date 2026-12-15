use std::fmt;

use crate::Location;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub location: Location,
    pub lexeme: String,
}

impl Token {
    pub fn new(kind: TokenKind, location: Location, lexeme: Option<String>) -> Self {
        Self {
            kind,
            location,
            lexeme: lexeme.unwrap_or_default(),
        }
    }

    pub fn is_eof(&self) -> bool {
        self.kind == TokenKind::Eof
    }
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({}) @ {}",
            self.kind,
            self.lexeme.escape_debug(),
            self.location
        )
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // EOF + whitespace tokens
    Eof,
    Newline,
    // 1-char tokens
    Colon,
    Comma,
    Tilde,
    At,
    // Multi-char tokens
    Keyword(Keyword),
    Literal,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code)]
pub enum Keyword {
    Recipe,
}
