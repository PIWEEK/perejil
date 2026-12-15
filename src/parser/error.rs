use crate::lexer::TokenKind;

use crate::Location;

fn format_expected(expected: &[TokenKind]) -> String {
    expected
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<String>>()
        .join(", ")
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ParserError {
    #[error("Unexpected token `{1}` at {0}. Expected: {expected}.", expected = format_expected(&.2))]
    UnexpectedToken(Location, String, Vec<TokenKind>),
}

pub type Result<T> = std::result::Result<T, ParserError>;
