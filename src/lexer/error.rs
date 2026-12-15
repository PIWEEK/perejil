use crate::Location;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum LexerError {
    #[error("Unexpected character `{1}` at {0}")]
    UnexpectedCharacter(Location, char),
}
