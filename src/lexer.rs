use peekmore::{PeekMore, PeekMoreIterator};
use std::str::Chars;

use crate::Location;

pub mod error;
pub mod token;
pub use error::LexerError;
pub use token::{Token, TokenKind};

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
            // TODO: actually implement this
            Err(LexerError::UnexpectedCharacter(self.current_location, x))
        } else {
            Ok(Token::new(TokenKind::Eof, self.start_location, None))
        }
    }

    fn advance(&mut self) -> Option<char> {
        let res = self.source.next();
        if let Some(x) = res {
            self.buffer.push(x);
            self.current_location.column += 1;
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
}
