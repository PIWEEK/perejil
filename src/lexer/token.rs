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
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} ({}) @ {}",
            self.kind,
            self.lexeme.escape_default(),
            self.location
        )
    }
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenKind {
    // EOF + whitespace tokens
    Eof,
    Newline,
    // 1-char tokens
    Colon,
    Comma,
    Exclamation,
    Tilde,
    // Multi-char tokens
    Literal,
    Keyword(Keyword),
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
