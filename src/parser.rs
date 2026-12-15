pub(crate) mod ast;
pub mod error;

use crate::Location;
use crate::lexer::{Keyword, Token, TokenKind};
use error::Result;

#[derive(Debug, Clone)]
pub(crate) struct Parser {
    tokens: Vec<Token>,
    idx: usize,
}

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, idx: 0 }
    }

    pub(crate) fn parse(&mut self) -> Result<ast::RecipeNode> {
        let mut recipe = ast::RecipeNode::default();

        let (title, location) = self.parse_header()?;
        recipe.title = title;
        recipe.location = location;

        Ok(recipe)
    }

    fn consume(&mut self, kind: TokenKind) -> Result<Token> {
        let token = self.tokens[self.idx].clone();
        self.idx += 1;

        if token.kind != kind {
            return Err(error::ParserError::UnexpectedToken(
                token.location,
                token.lexeme,
                vec![kind],
            ));
        }
        Ok(token)
    }

    fn parse_header(&mut self) -> Result<(String, Location)> {
        let recipe_token = self.consume(TokenKind::Keyword(Keyword::Recipe))?;
        let title_token = self.consume(TokenKind::Literal)?;

        Ok((title_token.lexeme, recipe_token.location))
    }
}
