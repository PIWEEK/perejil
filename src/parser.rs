pub(crate) mod ast;
pub mod error;

use crate::Location;
use crate::lexer::{Keyword, Token, TokenKind};
use error::Result;

#[derive(Debug, Clone)]
pub(crate) struct Parser {
    tokens: Vec<Token>,
    idx: usize,
    eof_seen: bool,
}

impl Parser {
    pub(crate) fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            idx: 0,
            eof_seen: false,
        }
    }

    pub(crate) fn parse(&mut self) -> Result<ast::RecipeNode> {
        let mut recipe = ast::RecipeNode::default();

        // skip newlines at the beginning of the file
        self.skip_newlines();

        let (title, location) = self.parse_header()?;
        recipe.title = title;
        recipe.location = location;

        loop {
            self.skip_newlines();

            // stop parsing at EOF
            if self.eof_seen || self.peek(&[TokenKind::Eof]).is_some() {
                break;
            }

            let step = self.parse_step()?;
            recipe.steps.push(step);
        }

        Ok(recipe)
    }

    fn consume(&mut self, kinds: &[TokenKind]) -> Result<Token> {
        let token = self.tokens[self.idx].clone();
        self.idx += 1;

        if !kinds.contains(&token.kind) {
            return Err(error::ParserError::UnexpectedToken(
                token.location,
                token.lexeme,
                kinds.to_vec(),
            ));
        }

        if token.kind == TokenKind::Eof {
            self.eof_seen = true;
        }

        Ok(token)
    }

    fn skip_newlines(&mut self) {
        while self.peek_and_consume(&[TokenKind::Newline]).is_some() {}
    }

    fn peek(&self, kinds: &[TokenKind]) -> Option<Token> {
        self.tokens
            .get(self.idx)
            .cloned()
            .filter(|token| kinds.contains(&token.kind))
    }

    fn peek_and_consume(&mut self, kinds: &[TokenKind]) -> Option<Token> {
        if let Some(token) = self.peek(kinds) {
            self.idx += 1;
            if token.kind == TokenKind::Eof {
                self.eof_seen = true;
            }

            Some(token)
        } else {
            None
        }
    }

    fn parse_header(&mut self) -> Result<(String, Location)> {
        let recipe_token = self.consume(&[TokenKind::Keyword(Keyword::Recipe)])?;
        let title_token = self.consume(&[TokenKind::Literal])?;
        self.consume(&[TokenKind::Newline, TokenKind::Eof])?;

        Ok((title_token.lexeme, recipe_token.location))
    }

    fn parse_step(&mut self) -> Result<ast::StepNode> {
        let action = self.consume(&[TokenKind::Literal])?;

        let mut step_node = ast::StepNode {
            action: action.lexeme,
            location: action.location,
            ..Default::default()
        };

        if self.peek_and_consume(&[TokenKind::Colon]).is_some() {
            step_node.ingredients = self.parse_ingredients()?;
        }

        if self.peek_and_consume(&[TokenKind::Tilde]).is_some() {
            let termination = self.consume(&[TokenKind::Literal])?;
            step_node.termination = Some(termination.lexeme);
        }

        if self.peek_and_consume(&[TokenKind::At]).is_some() {
            let note = self.consume(&[TokenKind::Literal])?;
            step_node.note = Some(note.lexeme);
        }

        self.peek_and_consume(&[TokenKind::Newline]);

        Ok(step_node)
    }

    fn parse_ingredients(&mut self) -> Result<Vec<String>> {
        let first = self.consume(&[TokenKind::Literal])?;
        let mut ingredients = vec![first.lexeme];

        while self.peek_and_consume(&[TokenKind::Comma]).is_some() {
            let ingredient = self.consume(&[TokenKind::Literal])?;
            ingredients.push(ingredient.lexeme);
        }

        Ok(ingredients)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn token(kind: TokenKind, lexeme: Option<&str>) -> Token {
        Token::new(kind, Location::default(), lexeme.map(|s| s.to_string()))
    }

    #[test]
    fn test_parse_header() {
        let tokens = vec![
            token(TokenKind::Keyword(Keyword::Recipe), Some("Recipe")),
            token(TokenKind::Literal, Some("My Recipe")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let (title, location) = parser.parse_header().unwrap();

        assert_eq!(title, "My Recipe");
        assert_eq!(location, Location::default());
    }

    #[test]
    fn test_parse_step_parses_an_action() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Cook the pasta")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Cook the pasta");
    }

    #[test]
    fn test_parse_step_parses_an_action_with_ingredients() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Boil")),
            token(TokenKind::Colon, Some(":")),
            token(TokenKind::Literal, Some("water")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Boil");
        assert_eq!(step.ingredients, vec!["water"]);
    }

    #[test]
    fn test_parse_step_parses_an_action_with_termination() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Boil")),
            token(TokenKind::Tilde, Some("~")),
            token(TokenKind::Literal, Some("until al dente")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Boil");
        assert_eq!(step.termination, Some("until al dente".to_string()));
    }

    #[test]
    fn test_parse_step_parses_an_action_with_note() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Boil")),
            token(TokenKind::At, Some("@")),
            token(TokenKind::Literal, Some("careful!")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Boil");
        assert_eq!(step.note, Some("careful!".to_string()));
    }

    #[test]
    fn test_parse_step_parses_a_step_with_all_fields() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Boil")),
            token(TokenKind::Colon, Some(":")),
            token(TokenKind::Literal, Some("water")),
            token(TokenKind::Tilde, Some("~")),
            token(TokenKind::Literal, Some("until al dente")),
            token(TokenKind::At, Some("@")),
            token(TokenKind::Literal, Some("careful!")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Boil");
        assert_eq!(step.ingredients, vec!["water"]);
        assert_eq!(step.termination, Some("until al dente".to_string()));
        assert_eq!(step.note, Some("careful!".to_string()));
    }

    #[test]
    fn test_parse_ingredients_parses_a_single_ingredient() {
        let tokens = vec![token(TokenKind::Literal, Some("1 cup of flour"))];
        let mut parser = Parser::new(tokens);

        let ingredients = parser.parse_ingredients().unwrap();

        assert_eq!(ingredients, vec!["1 cup of flour"]);
    }

    #[test]
    fn test_parse_ingredients_parses_multiple_ingredients() {
        let tokens = vec![
            token(TokenKind::Literal, Some("onion")),
            token(TokenKind::Comma, Some(",")),
            token(TokenKind::Literal, Some("olive oil")),
            token(TokenKind::Comma, Some(",")),
            token(TokenKind::Literal, Some("garlic")),
            token(TokenKind::Newline, None),
        ];
        let mut parser = Parser::new(tokens);

        let ingredients = parser.parse_ingredients().unwrap();

        assert_eq!(ingredients, vec!["onion", "olive oil", "garlic"]);
    }

    #[test]
    fn test_parse_handles_steps_terminated_with_eof() {
        let tokens = vec![
            token(TokenKind::Literal, Some("Boil")),
            token(TokenKind::Eof, None),
        ];
        let mut parser = Parser::new(tokens);

        let step = parser.parse_step().unwrap();

        assert_eq!(step.action, "Boil");
    }
}
