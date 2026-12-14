pub(crate) mod lexer;
use lexer::{Lexer, TokenKind};

use anyhow::Result;

pub fn transpile(source: &str) -> Result<String> {
    let mut lexer = Lexer::new(source);
    let mut out = Vec::new();
    loop {
        let token = lexer.scan_token()?;
        out.push(token.clone());
        if token.kind == TokenKind::Eof {
            break;
        }
    }

    Ok(out
        .iter()
        .map(|t| t.to_string())
        .collect::<Vec<String>>()
        .join("\n"))
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Location {
    pub line: usize,
    pub column: usize,
}

impl std::fmt::Display for Location {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Line {}, Column {}", self.line, self.column)
    }
}

impl Default for Location {
    fn default() -> Self {
        Self { line: 1, column: 1 }
    }
}
