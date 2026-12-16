pub(crate) mod analyzer;
pub(crate) mod generator;
pub(crate) mod lexer;
pub(crate) mod parser;
#[cfg(target_arch = "wasm32")]
mod wasm;

use analyzer::Analyzer;
use anyhow::Result;
use generator::Generator;
use lexer::{Lexer, Token};
use parser::{Parser, ast};

fn scan(source: &str) -> Result<Vec<Token>> {
    let mut lexer = Lexer::new(source);
    let mut out = Vec::new();
    loop {
        let token = lexer.scan_token()?;
        out.push(token.clone());
        if token.is_eof() {
            break;
        }
    }
    Ok(out)
}

fn parse(tokens: Vec<Token>) -> Result<ast::RecipeNode> {
    let mut parser = Parser::new(tokens);
    let ast = parser.parse()?;
    Ok(ast)
}

fn generate_mermaid_code(ast: ast::RecipeNode, ids: Vec<String>) -> String {
    let generator = Generator::new(ast, ids);
    generator.to_mermaid()
}

pub fn transpile(source: &str) -> Result<String> {
    let tokens = scan(source)?;
    let ast = parse(tokens)?;
    let ids = Analyzer::generate_action_ids(&ast);

    let output = generate_mermaid_code(ast, ids);
    Ok(output)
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

#[cfg(test)]
mod tests {
    use super::*;
    use lexer::{Keyword, TokenKind};

    fn assert_token(t: &Token, expected_kind: &TokenKind, expected_lexeme: &str) {
        assert_eq!(&t.kind, expected_kind);
        assert_eq!(&t.lexeme, expected_lexeme);
    }

    #[test]
    fn test_scan_returns_a_list_of_tokens() {
        let source = r"recipe Sofrito
sauté: onion, olive oil, salt ~ until translucent
sauté: garlic ~ 1 min @ Garlic burns fast!
Taste for salt/sugar";
        let output = scan(source).unwrap();
        let expected = vec![
            (TokenKind::Keyword(Keyword::Recipe), "recipe"),
            (TokenKind::Literal, "Sofrito"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Literal, "sauté"),
            (TokenKind::Colon, ":"),
            (TokenKind::Literal, "onion"),
            (TokenKind::Comma, ","),
            (TokenKind::Literal, "olive oil"),
            (TokenKind::Comma, ","),
            (TokenKind::Literal, "salt"),
            (TokenKind::Tilde, "~"),
            (TokenKind::Literal, "until translucent"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Literal, "sauté"),
            (TokenKind::Colon, ":"),
            (TokenKind::Literal, "garlic"),
            (TokenKind::Tilde, "~"),
            (TokenKind::Literal, "1 min"),
            (TokenKind::At, "@"),
            (TokenKind::Literal, "Garlic burns fast!"),
            (TokenKind::Newline, "\n"),
            (TokenKind::Literal, "Taste for salt/sugar"),
        ];
        for (token, (kind, lexeme)) in output.iter().zip(expected.iter()) {
            assert_token(token, kind, lexeme);
        }
    }
}
